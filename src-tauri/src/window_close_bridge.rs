//! A bounded startup handshake for native close events. No queued exit.
use std::sync::Mutex;

#[derive(Default)]
struct State { ready: bool, early: bool }
#[derive(Default)]
pub struct CloseBridge(Mutex<State>);
impl CloseBridge {
    /// False means the request was noted but MUST NOT be replayed as an exit.
    pub fn can_emit(&self) -> Result<bool, String> {
        let mut state = self.0.lock().map_err(|_| "Canal de fermeture indisponible.".to_owned())?;
        if !state.ready { state.early = true; }
        Ok(state.ready)
    }
    /// Called only after the renderer has installed its listener. An early
    /// request is a notification to retry, not permission to quit.
    pub fn register(&self) -> Result<bool, String> {
        let mut state = self.0.lock().map_err(|_| "Canal de fermeture indisponible.".to_owned())?;
        state.ready = true;
        Ok(std::mem::take(&mut state.early))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn early_requests_coalesce_without_exit_replay() {
        let bridge = CloseBridge::default();
        for _ in 0..100 { assert!(!bridge.can_emit().unwrap()); }
        assert!(bridge.register().unwrap());
        assert!(!bridge.register().unwrap());
        assert!(bridge.can_emit().unwrap());
    }
    #[test] fn normal_registration_has_no_pending_request() {
        let bridge = CloseBridge::default();
        assert!(!bridge.register().unwrap());
        assert!(bridge.can_emit().unwrap());
    }
}
