//! Multi-listener lifecycle management for `blaze-redirector`.

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use blaze_runtime::redirector::{RedirectError, RedirectorConfig, handle_redirector_connection};
use blaze_runtime::{ACCEPT_ERROR_BACKOFF, AcceptErrorAction, classify_accept_error};
use thiserror::Error;
use tokio::net::TcpListener;
use tokio::sync::{Semaphore, watch};
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::timeout;
use tracing::{debug, error, info, warn};

use crate::config::ValidatedConfig;
use crate::router::ListenerRouteTable;

const SHUTDOWN_DRAIN_TIMEOUT: Duration = Duration::from_secs(5);

struct FatalSignalOnDrop {
    tx: watch::Sender<bool>,
    armed: bool,
}

impl FatalSignalOnDrop {
    fn new(tx: watch::Sender<bool>) -> Self {
        Self { tx, armed: true }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for FatalSignalOnDrop {
    fn drop(&mut self) {
        if self.armed {
            let _ = self.tx.send(true);
        }
    }
}

/// Errors returned while binding redirector TCP listeners.
#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("failed to bind listener '{name}' on {addr}: {source}")]
    Bind {
        name: String,
        addr: SocketAddr,
        #[source]
        source: io::Error,
    },
}

/// Running multi-listener `blaze-redirector` daemon handle.
pub struct RunningRedirector {
    bound_addrs: Vec<(String, SocketAddr)>,
    shutdown_tx: watch::Sender<bool>,
    fatal_rx: watch::Receiver<bool>,
    tasks: Vec<(String, JoinHandle<Result<(), RedirectError>>)>,
}

impl RunningRedirector {
    /// Bind every enabled listener in `cfg` before spawning tasks, then start serving.
    pub async fn start(cfg: &ValidatedConfig) -> Result<Self, RuntimeError> {
        for warning in &cfg.warnings {
            warn!(warning = %warning, "blaze-redirector configuration warning");
        }

        let mut bound = Vec::with_capacity(cfg.listeners.len());
        let mut bound_addrs = Vec::with_capacity(cfg.listeners.len());

        for listener_cfg in &cfg.listeners {
            let tcp = TcpListener::bind(listener_cfg.bind)
                .await
                .map_err(|source| RuntimeError::Bind {
                    name: listener_cfg.name.clone(),
                    addr: listener_cfg.bind,
                    source,
                })?;
            let local_addr = tcp.local_addr().map_err(|source| RuntimeError::Bind {
                name: listener_cfg.name.clone(),
                addr: listener_cfg.bind,
                source,
            })?;
            bound_addrs.push((listener_cfg.name.clone(), local_addr));
            bound.push((listener_cfg, tcp, local_addr));
        }

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let (fatal_tx, fatal_rx) = watch::channel(false);
        let mut tasks = Vec::with_capacity(bound.len());

        for (listener_cfg, tcp, local_addr) in bound {
            let routes = cfg.routes_for_listener(&listener_cfg.name);
            let route_count = routes.len();
            if let Some(tls) = &listener_cfg.tls
                && !tls.warnings.is_empty()
            {
                warn!(
                    listener = %listener_cfg.name,
                    warnings = %tls.warnings.join("; "),
                    "ProtoSSL/TLS certificate audit warnings (non-fatal)"
                );
            }
            if listener_cfg.payload_preview_bytes > 0 {
                warn!(
                    listener = %listener_cfg.name,
                    payload_preview_bytes = listener_cfg.payload_preview_bytes,
                    "HTTP payload preview logging is enabled; debug logs may capture client FPID data"
                );
            }
            let provider = Arc::new(ListenerRouteTable::from_routes(&listener_cfg.name, routes));
            let max_connections = listener_cfg.max_connections.max(1);
            let runtime_cfg = Arc::new(RedirectorConfig {
                protocol: listener_cfg.protocol.to_runtime_protocol(),
                tls: listener_cfg.tls.as_ref().map(|t| t.acceptor.clone()),
                max_frame_bytes: listener_cfg.max_frame_bytes,
                handshake_timeout: listener_cfg.handshake_timeout,
                io_timeout: listener_cfg.io_timeout,
                payload_preview_bytes: listener_cfg.payload_preview_bytes,
                include_empty_lists_in_tdf: listener_cfg.include_empty_lists,
            });

            info!(
                listener = %listener_cfg.name,
                bind = %local_addr,
                protocol = ?listener_cfg.protocol,
                secure = listener_cfg.tls.is_some(),
                routes = route_count,
                max_connections,
                "starting Blaze Redirector listener"
            );

            let listener_name = listener_cfg.name.clone();
            let task_label = format!("{} ({local_addr})", listener_cfg.name);
            let listen_label = local_addr.to_string();
            let mut rx = shutdown_rx.clone();
            let task_fatal_tx = fatal_tx.clone();
            let handle = tokio::spawn(async move {
                let mut fatal_guard = FatalSignalOnDrop::new(task_fatal_tx);
                let permits = Arc::new(Semaphore::new(max_connections));
                let mut connections: JoinSet<()> = JoinSet::new();
                let mut fatal_err = None;
                loop {
                    while connections.try_join_next().is_some() {}
                    let accepted = tokio::select! {
                        res = tcp.accept() => res,
                        Some(_) = connections.join_next(), if !connections.is_empty() => continue,
                        _ = rx.wait_for(|&stopped| stopped) => break,
                    };
                    let (stream, peer) = match accepted {
                        Ok(pair) => pair,
                        Err(err) => match classify_accept_error(&err) {
                            AcceptErrorAction::RetryNow => {
                                debug!(listener = %listener_name, error = %err, "transient redirector TCP accept error");
                                continue;
                            }
                            AcceptErrorAction::Backoff => {
                                warn!(listener = %listener_name, error = %err, "redirector TCP accept resource limit reached; backing off");
                                tokio::select! {
                                    () = tokio::time::sleep(ACCEPT_ERROR_BACKOFF) => {}
                                    _ = rx.wait_for(|&stopped| stopped) => break,
                                }
                                continue;
                            }
                            AcceptErrorAction::Fatal => {
                                error!(listener = %listener_name, error = %err, "fatal redirector TCP accept error; stopping listener");
                                fatal_err = Some(RedirectError::Accept {
                                    listen: listen_label.clone(),
                                    source: err,
                                });
                                break;
                            }
                        },
                    };
                    let Ok(permit) = Arc::clone(&permits).try_acquire_owned() else {
                        warn!(
                            listener = %listener_name,
                            %peer,
                            max_connections,
                            "redirector connection limit reached; dropping"
                        );
                        continue;
                    };
                    let cfg_clone = Arc::clone(&runtime_cfg);
                    let prov_clone = Arc::clone(&provider);
                    connections.spawn(async move {
                        let _permit = permit;
                        handle_redirector_connection(stream, peer, cfg_clone, prov_clone).await;
                    });
                }

                // Close the listening socket immediately before draining in-flight connections so
                // the OS stops queuing new TCP handshakes and the port can be rebound promptly.
                drop(tcp);

                if !connections.is_empty()
                    && timeout(SHUTDOWN_DRAIN_TIMEOUT, async {
                        while connections.join_next().await.is_some() {}
                    })
                    .await
                    .is_err()
                {
                    warn!(
                        listener = %listener_name,
                        remaining = connections.len(),
                        "redirector shutdown drain timed out; aborting remaining connections"
                    );
                    connections.abort_all();
                    while connections.join_next().await.is_some() {}
                }

                match fatal_err {
                    Some(err) => Err(err),
                    None => {
                        fatal_guard.disarm();
                        Ok(())
                    }
                }
            });
            tasks.push((task_label, handle));
        }

        Ok(Self {
            bound_addrs,
            shutdown_tx,
            fatal_rx,
            tasks,
        })
    }

    /// Return `(listener_name, bound_addr)` pairs for all active listeners.
    #[must_use]
    pub fn bound_addrs(&self) -> &[(String, SocketAddr)] {
        &self.bound_addrs
    }

    /// Look up the actual bound address of a named listener.
    #[must_use]
    pub fn addr_for(&self, listener_name: &str) -> Option<SocketAddr> {
        self.bound_addrs
            .iter()
            .find(|(name, _)| name == listener_name)
            .map(|(_, addr)| *addr)
    }

    /// Wait until either `shutdown_signal` completes or any listener fails fatally, then drain
    /// all listeners and return any fatal [`RedirectError`].
    pub async fn run_until<F: Future<Output = ()>>(
        mut self,
        shutdown_signal: F,
    ) -> Result<(), RedirectError> {
        tokio::select! {
            () = shutdown_signal => {
                info!("shutdown signal received; draining redirector listeners");
            }
            _ = self.fatal_rx.wait_for(|&failed| failed) => {
                error!("fatal listener error detected; shutting down remaining listeners");
            }
        }
        self.shutdown_collecting_error().await
    }

    async fn shutdown_collecting_error(self) -> Result<(), RedirectError> {
        let _ = self.shutdown_tx.send(true);
        let mut first_err = None;
        for (listen, task) in self.tasks {
            match task.await {
                Ok(Ok(())) => {}
                Ok(Err(err)) => {
                    if first_err.is_none() {
                        first_err = Some(err);
                    }
                }
                Err(join_err) => {
                    let reason = join_err.to_string();
                    error!(listener = %listen, error = %reason, "redirector listener task terminated unexpectedly");
                    if first_err.is_none() {
                        first_err = Some(RedirectError::ListenerPanicked { listen, reason });
                    }
                }
            }
        }
        match first_err {
            Some(err) => Err(err),
            None => Ok(()),
        }
    }

    /// Signal all listeners to stop accepting and await graceful drain.
    pub async fn shutdown(self) {
        let _ = self.shutdown_collecting_error().await;
    }
}
