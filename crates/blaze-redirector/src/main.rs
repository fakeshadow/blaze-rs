#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

use blaze_redirector::{RunningRedirector, ValidatedConfig};

#[derive(Debug, Parser)]
#[command(
    name = "blaze-redirector",
    version,
    about = "Standalone stateless multi-title EA Blaze Redirector microservice"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Validate TOML configuration, routes, and ProtoSSL TLS credentials without binding sockets.
    CheckConfig {
        /// Path to the TOML configuration file.
        #[arg(long, value_name = "PATH")]
        config: PathBuf,
    },
    /// Validate configuration and run all enabled Blaze Redirector listeners.
    Serve {
        /// Path to the TOML configuration file.
        #[arg(long, value_name = "PATH")]
        config: PathBuf,
    },
}

fn init_logging(default_filter: &str) {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .try_init();
}

async fn wait_for_shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut sigterm = signal(SignalKind::terminate()).ok();
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {},
            _ = async {
                if let Some(ref mut s) = sigterm {
                    s.recv().await;
                } else {
                    std::future::pending::<()>().await;
                }
            } => {},
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

fn print_check_report(cfg: &ValidatedConfig) {
    println!("blaze-redirector check-config: OK");
    println!("  config_path: {}", cfg.config_path.display());
    println!("  listeners:   {}", cfg.listeners.len());
    for l in &cfg.listeners {
        let route_count = cfg.routes_for_listener(&l.name).len();
        match &l.tls {
            Some(tls) => {
                let sha = tls
                    .audit
                    .as_ref()
                    .map_or("<no-audit>", |a| a.leaf_sha256_hex.as_str());
                println!(
                    "    - {} ({:?}) bind={} tls={}..={} routes={} cert_sha256={}",
                    l.name,
                    l.protocol,
                    l.bind,
                    tls.min_version.label(),
                    tls.max_version.label(),
                    route_count,
                    sha
                );
                if !tls.warnings.is_empty() {
                    println!(
                        "      ProtoSSL audit note (non-fatal): {}",
                        tls.warnings.join("; ")
                    );
                }
            }
            None => {
                println!(
                    "    - {} ({:?}) bind={} tls=plaintext routes={}",
                    l.name, l.protocol, l.bind, route_count
                );
            }
        }
    }
    println!("  routes:      {}", cfg.routes.len());
    for r in &cfg.routes {
        println!(
            "    - {} services={:?} -> {}:{} (host='{}', secure={}, certs={})",
            r.name,
            r.service_names_lower,
            r.ip,
            r.port,
            r.hostname,
            r.secure,
            r.ca_certificates_der.len()
        );
    }
    if !cfg.warnings.is_empty() {
        println!("  warnings:");
        for w in &cfg.warnings {
            println!("    - {w}");
        }
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Command::CheckConfig { config } => match ValidatedConfig::load_from_path(&config, true) {
            Ok(validated) => {
                print_check_report(&validated);
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("blaze-redirector check-config failed: {err}");
                ExitCode::FAILURE
            }
        },
        Command::Serve { config } => {
            let validated = match ValidatedConfig::load_from_path(&config, true) {
                Ok(v) => v,
                Err(err) => {
                    eprintln!("blaze-redirector startup validation failed: {err}");
                    return ExitCode::FAILURE;
                }
            };
            init_logging(&validated.log_filter);
            info!(
                version = env!("CARGO_PKG_VERSION"),
                config_path = %validated.config_path.display(),
                listeners = validated.listeners.len(),
                routes = validated.routes.len(),
                "starting blaze-redirector"
            );

            let running = match RunningRedirector::start(&validated).await {
                Ok(r) => r,
                Err(err) => {
                    error!(error = %err, "failed to bind blaze-redirector listeners");
                    return ExitCode::FAILURE;
                }
            };

            if let Err(err) = running.run_until(wait_for_shutdown_signal()).await {
                error!(error = %err, "blaze-redirector terminated due to fatal listener error");
                return ExitCode::FAILURE;
            }
            info!("blaze-redirector stopped cleanly");
            ExitCode::SUCCESS
        }
    }
}
