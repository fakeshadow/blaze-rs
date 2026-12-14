//! Internal async I/O and listener shutdown helpers shared across runtime listeners.

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::io::{AsyncWrite, AsyncWriteExt};
use tokio::sync::watch;
use tokio::time::timeout;

pub(crate) fn display_local_addr(res: io::Result<SocketAddr>) -> String {
    res.map_or_else(|_| "unknown".to_owned(), |a| a.to_string())
}

/// Delay after a transient resource-exhaustion `TcpListener::accept` error before retrying.
pub const ACCEPT_ERROR_BACKOFF: Duration = Duration::from_millis(50);

/// Classification of an `io::Error` returned by [`tokio::net::TcpListener::accept`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcceptErrorAction {
    /// Per-connection abort or transient wakeup: log at debug level and continue immediately.
    RetryNow,
    /// Descriptor/buffer pressure (`EMFILE`/`ENFILE`/`ENOBUFS`/`ENOMEM`): sleep [`ACCEPT_ERROR_BACKOFF`] and retry.
    Backoff,
    /// Non-transient listener socket error (`EBADF`/`EINVAL`/`ENOTSOCK`/`PermissionDenied`, etc.): stop accepting.
    Fatal,
}

/// Classify a [`tokio::net::TcpListener::accept`] error into immediate retry, resource backoff, or fatal stop.
#[must_use]
pub fn classify_accept_error(err: &io::Error) -> AcceptErrorAction {
    match err.kind() {
        io::ErrorKind::ConnectionRefused
        | io::ErrorKind::ConnectionAborted
        | io::ErrorKind::ConnectionReset
        | io::ErrorKind::TimedOut
        | io::ErrorKind::WouldBlock
        | io::ErrorKind::Interrupted => AcceptErrorAction::RetryNow,
        io::ErrorKind::OutOfMemory => AcceptErrorAction::Backoff,
        _ => {
            if is_resource_exhaustion_os_error(err.raw_os_error()) {
                AcceptErrorAction::Backoff
            } else {
                AcceptErrorAction::Fatal
            }
        }
    }
}

fn is_resource_exhaustion_os_error(raw: Option<i32>) -> bool {
    let Some(code) = raw else {
        return false;
    };
    #[cfg(windows)]
    {
        // WSAEMFILE (10024), WSAENOBUFS (10055), ERROR_TOO_MANY_OPEN_FILES (4)
        matches!(code, 4 | 10_024 | 10_055)
    }
    #[cfg(target_os = "linux")]
    {
        // ENOMEM (12), ENFILE (23), EMFILE (24), ENOBUFS (105)
        matches!(code, 12 | 23 | 24 | 105)
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        // ENOMEM (12), ENFILE (23), EMFILE (24), BSD/macOS ENOBUFS (55)
        matches!(code, 12 | 23 | 24 | 55)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = code;
        false
    }
}

/// Race `fut` against an optional `watch::Receiver<bool>` shutdown signal.
/// Returns `None` once shutdown becomes `true`.
pub(crate) async fn select_or_shutdown<T, F>(
    shutdown: &mut Option<watch::Receiver<bool>>,
    fut: F,
) -> Option<T>
where
    F: Future<Output = T>,
{
    let Some(rx) = shutdown.as_mut() else {
        return Some(fut.await);
    };
    if *rx.borrow() {
        return None;
    }
    tokio::pin!(fut);
    loop {
        tokio::select! {
            changed = rx.changed() => {
                match changed {
                    Ok(()) if *rx.borrow() => return None,
                    Ok(()) => {}
                    Err(_) => return Some(fut.await),
                }
            }
            res = &mut fut => return Some(res),
        }
    }
}

pub(crate) async fn write_all_flush_timeout<S: AsyncWrite + Unpin>(
    stream: &mut S,
    data: &[u8],
    dur: Duration,
    timeout_msg: &'static str,
) -> io::Result<()> {
    timeout(dur, async {
        stream.write_all(data).await?;
        stream.flush().await
    })
    .await
    .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, timeout_msg))?
}
