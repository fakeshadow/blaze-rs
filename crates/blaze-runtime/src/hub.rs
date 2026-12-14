//! Active Blaze session registry and asynchronous notification fan-out hub.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use blaze_proto::BlazeFrame;
use parking_lot::RwLock;
use tokio::sync::mpsc;

/// Outbound server-push notification sender supporting bounded and unbounded channels.
#[derive(Debug)]
pub enum NotifSender<F> {
    Bounded(mpsc::Sender<F>),
    Unbounded(mpsc::UnboundedSender<F>),
}

impl<F> Clone for NotifSender<F> {
    fn clone(&self) -> Self {
        match self {
            Self::Bounded(tx) => Self::Bounded(tx.clone()),
            Self::Unbounded(tx) => Self::Unbounded(tx.clone()),
        }
    }
}

impl<F> NotifSender<F> {
    pub fn bounded(tx: mpsc::Sender<F>) -> Self {
        Self::Bounded(tx)
    }
    pub fn unbounded(tx: mpsc::UnboundedSender<F>) -> Self {
        Self::Unbounded(tx)
    }

    /// Best-effort non-blocking enqueue; returns `true` if queued.
    pub fn try_send(&self, frame: F) -> bool {
        match self {
            Self::Bounded(tx) => tx.try_send(frame).is_ok(),
            Self::Unbounded(tx) => tx.send(frame).is_ok(),
        }
    }
}

/// Inbound server-push notification receiver driven by [`crate::BlazeServer`].
pub enum NotifReceiver<F> {
    None,
    Bounded(mpsc::Receiver<F>),
    Unbounded(mpsc::UnboundedReceiver<F>),
}

impl<F> NotifReceiver<F> {
    pub fn none() -> Self {
        Self::None
    }
    pub fn bounded(rx: mpsc::Receiver<F>) -> Self {
        Self::Bounded(rx)
    }
    pub fn unbounded(rx: mpsc::UnboundedReceiver<F>) -> Self {
        Self::Unbounded(rx)
    }
    pub fn is_active(&self) -> bool {
        !matches!(self, Self::None)
    }

    /// Non-blocking drain used prior to entering `tokio::select!`.
    pub fn try_recv(&mut self) -> Result<F, mpsc::error::TryRecvError> {
        match self {
            Self::None => Err(mpsc::error::TryRecvError::Empty),
            Self::Bounded(rx) => rx.try_recv(),
            Self::Unbounded(rx) => rx.try_recv(),
        }
    }

    /// Await the next server-pushed notification. Pending forever when [`Self::None`].
    pub async fn recv(&mut self) -> Option<F> {
        match self {
            Self::None => std::future::pending().await,
            Self::Bounded(rx) => rx.recv().await,
            Self::Unbounded(rx) => rx.recv().await,
        }
    }
}

#[derive(Debug, Clone)]
struct HubEntry<F, S> {
    blaze_id: i64,
    session_key: Option<String>,
    state: S,
    notif_tx: NotifSender<F>,
}

struct HubInner<F, S> {
    by_session_id: HashMap<u64, HubEntry<F, S>>,
    by_blaze_id: HashMap<i64, u64>,
    by_session_key: HashMap<String, u64>,
}

impl<F, S> HubInner<F, S> {
    fn unlink_session_key(&mut self, session_id: u64, session_key: Option<&str>) {
        if let Some(key) = session_key
            && self.by_session_key.get(key).copied() == Some(session_id)
        {
            self.by_session_key.remove(key);
        }
    }
}

/// Thread-safe registry of active Blaze sessions indexed by `session_id`, `blaze_id`,
/// and optional `Fire2Metadata.SKEY` session key.
///
/// Reconnect-safe: if a player opens a new connection with the same `blaze_id` before the
/// old socket closes, removing the stale `session_id` does not clobber the newer session's
/// `blaze_id` or `session_key` mappings.
pub struct SessionHub<F: BlazeFrame, S: Clone + Send + Sync + 'static> {
    next_session_id: AtomicU64,
    inner: RwLock<HubInner<F, S>>,
}

impl<F: BlazeFrame, S: Clone + Send + Sync + 'static> Default for SessionHub<F, S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<F: BlazeFrame, S: Clone + Send + Sync + 'static> SessionHub<F, S> {
    pub fn new() -> Self {
        Self::with_initial_session_id(1000)
    }

    pub fn with_initial_session_id(initial_session_id: u64) -> Self {
        Self {
            next_session_id: AtomicU64::new(initial_session_id),
            inner: RwLock::new(HubInner {
                by_session_id: HashMap::new(),
                by_blaze_id: HashMap::new(),
                by_session_key: HashMap::new(),
            }),
        }
    }

    pub fn alloc_session_id(&self) -> u64 {
        self.next_session_id.fetch_add(1, Ordering::Relaxed)
    }

    /// Register or replace a live session for `(session_id, blaze_id)`.
    pub fn register(&self, session_id: u64, blaze_id: i64, state: S, notif_tx: NotifSender<F>) {
        self.register_inner(session_id, blaze_id, None, state, notif_tx);
    }

    /// Register or replace a live session indexed by `session_id`, `blaze_id`, and `session_key`
    /// (`Fire2Metadata.SKEY`, re-attached automatically by BlazeSDK 14 clients on reconnect).
    pub fn register_with_session_key(
        &self,
        session_id: u64,
        blaze_id: i64,
        session_key: impl Into<String>,
        state: S,
        notif_tx: NotifSender<F>,
    ) {
        self.register_inner(
            session_id,
            blaze_id,
            Some(session_key.into()),
            state,
            notif_tx,
        );
    }

    fn register_inner(
        &self,
        session_id: u64,
        blaze_id: i64,
        session_key: Option<String>,
        state: S,
        notif_tx: NotifSender<F>,
    ) {
        let mut guard = self.inner.write();
        if let Some(prev_sid) = guard.by_blaze_id.insert(blaze_id, session_id)
            && prev_sid != session_id
            && let Some(prev_entry) = guard.by_session_id.remove(&prev_sid)
        {
            guard.unlink_session_key(prev_sid, prev_entry.session_key.as_deref());
        }
        if let Some(prev_entry) = guard.by_session_id.remove(&session_id) {
            guard.unlink_session_key(session_id, prev_entry.session_key.as_deref());
        }
        if let Some(key) = session_key.as_ref() {
            guard.by_session_key.insert(key.clone(), session_id);
        }
        guard.by_session_id.insert(
            session_id,
            HubEntry {
                blaze_id,
                session_key,
                state,
                notif_tx,
            },
        );
    }

    /// Remove a session by `session_id`, cleaning up `blaze_id` and `session_key` indexes only
    /// if they still point to this `session_id`.
    pub fn remove_session(&self, session_id: u64) -> Option<S> {
        let mut guard = self.inner.write();
        let removed = guard.by_session_id.remove(&session_id)?;
        if guard.by_blaze_id.get(&removed.blaze_id).copied() == Some(session_id) {
            guard.by_blaze_id.remove(&removed.blaze_id);
        }
        guard.unlink_session_key(session_id, removed.session_key.as_deref());
        Some(removed.state)
    }

    /// Remove `blaze_id` only if its active `session_id` equals `expected_session_id`.
    /// Returns `true` if this connection was the active owner and was removed.
    pub fn remove_if_session_matches(&self, blaze_id: i64, expected_session_id: u64) -> bool {
        let mut guard = self.inner.write();
        if guard.by_blaze_id.get(&blaze_id).copied() != Some(expected_session_id) {
            return false;
        }
        guard.by_blaze_id.remove(&blaze_id);
        if let Some(removed) = guard.by_session_id.remove(&expected_session_id) {
            guard.unlink_session_key(expected_session_id, removed.session_key.as_deref());
        }
        true
    }

    pub fn get(&self, session_id: u64) -> Option<S> {
        self.inner
            .read()
            .by_session_id
            .get(&session_id)
            .map(|e| e.state.clone())
    }

    pub fn get_by_blaze_id(&self, blaze_id: i64) -> Option<S> {
        let guard = self.inner.read();
        let sid = *guard.by_blaze_id.get(&blaze_id)?;
        guard.by_session_id.get(&sid).map(|e| e.state.clone())
    }

    /// Look up active session state by `Fire2Metadata.SKEY`.
    pub fn get_by_session_key(&self, session_key: &str) -> Option<S> {
        let guard = self.inner.read();
        let sid = *guard.by_session_key.get(session_key)?;
        guard.by_session_id.get(&sid).map(|e| e.state.clone())
    }

    /// Look up `(session_id, blaze_id)` for an active `Fire2Metadata.SKEY`.
    pub fn resolve_session_key(&self, session_key: &str) -> Option<(u64, i64)> {
        let guard = self.inner.read();
        let sid = *guard.by_session_key.get(session_key)?;
        let entry = guard.by_session_id.get(&sid)?;
        Some((sid, entry.blaze_id))
    }

    pub fn update<U: FnOnce(&mut S)>(&self, session_id: u64, f: U) -> Option<S> {
        let mut guard = self.inner.write();
        let entry = guard.by_session_id.get_mut(&session_id)?;
        f(&mut entry.state);
        Some(entry.state.clone())
    }

    pub fn update_by_blaze_id<U: FnOnce(&mut S)>(&self, blaze_id: i64, f: U) -> Option<S> {
        let mut guard = self.inner.write();
        let sid = *guard.by_blaze_id.get(&blaze_id)?;
        let entry = guard.by_session_id.get_mut(&sid)?;
        f(&mut entry.state);
        Some(entry.state.clone())
    }

    /// Atomically update `blaze_id`'s session state and enqueue any returned notification frames
    /// under the hub write lock so concurrent callers cannot interleave frames ahead of them.
    /// Returns `true` if `blaze_id` is registered.
    pub fn update_and_send_by_blaze_id<U, I>(&self, blaze_id: i64, f: U) -> bool
    where
        U: FnOnce(&mut S) -> I,
        I: IntoIterator<Item = F>,
    {
        let mut guard = self.inner.write();
        let Some(&sid) = guard.by_blaze_id.get(&blaze_id) else {
            return false;
        };
        let Some(entry) = guard.by_session_id.get_mut(&sid) else {
            return false;
        };
        for frame in f(&mut entry.state) {
            if !entry.notif_tx.try_send(frame) {
                break;
            }
        }
        true
    }

    pub fn all_sessions(&self) -> Vec<S> {
        self.inner
            .read()
            .by_session_id
            .values()
            .map(|e| e.state.clone())
            .collect()
    }

    pub fn online_count(&self) -> usize {
        self.inner.read().by_session_id.len()
    }

    pub fn send_to_session(&self, session_id: u64, frame: F) -> bool {
        let tx = self
            .inner
            .read()
            .by_session_id
            .get(&session_id)
            .map(|e| e.notif_tx.clone());
        tx.is_some_and(|sender| sender.try_send(frame))
    }

    pub fn send_to_blaze_id(&self, blaze_id: i64, frame: F) -> bool {
        let tx = {
            let guard = self.inner.read();
            guard
                .by_blaze_id
                .get(&blaze_id)
                .and_then(|sid| guard.by_session_id.get(sid))
                .map(|e| e.notif_tx.clone())
        };
        tx.is_some_and(|sender| sender.try_send(frame))
    }

    pub fn send_many_to_blaze_id(&self, blaze_id: i64, frames: impl IntoIterator<Item = F>) {
        let tx = {
            let guard = self.inner.read();
            guard
                .by_blaze_id
                .get(&blaze_id)
                .and_then(|sid| guard.by_session_id.get(sid))
                .map(|e| e.notif_tx.clone())
        };
        if let Some(sender) = tx {
            for frame in frames {
                if !sender.try_send(frame) {
                    break;
                }
            }
        }
    }

    pub fn broadcast_to_blaze_ids(&self, blaze_ids: &[i64], frame: F) {
        let senders: Vec<NotifSender<F>> = {
            let guard = self.inner.read();
            blaze_ids
                .iter()
                .filter_map(|bid| {
                    guard
                        .by_blaze_id
                        .get(bid)
                        .and_then(|sid| guard.by_session_id.get(sid))
                })
                .map(|e| e.notif_tx.clone())
                .collect()
        };
        for tx in senders {
            let _ = tx.try_send(frame.clone());
        }
    }

    pub fn broadcast_all(&self, frame: F) {
        let senders: Vec<NotifSender<F>> = self
            .inner
            .read()
            .by_session_id
            .values()
            .map(|e| e.notif_tx.clone())
            .collect();
        for tx in senders {
            let _ = tx.try_send(frame.clone());
        }
    }
}

#[cfg(test)]
mod tests;
