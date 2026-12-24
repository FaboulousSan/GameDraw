//! Windows-only, session-local wake signal. The profile lease remains authoritative.
//! No command payload, files, network listeners, additional dependencies or periodic polling.
use sha2::{Digest, Sha256};
use std::{io, path::Path, thread, time::{Duration, Instant}};
use tauri::AppHandle;

const EVENT_MODIFY_STATE: u32 = 0x0002;
const ERROR_FILE_NOT_FOUND: i32 = 2;
const ERROR_ALREADY_EXISTS: i32 = 183;
const WAIT_OBJECT_0: u32 = 0;
const INFINITE: u32 = 0xffff_ffff;
#[link(name = "kernel32")]
extern "system" {
    fn CreateEventW(attributes: *const std::ffi::c_void, manual_reset: i32, initial_state: i32, name: *const u16) -> isize;
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> isize;
    fn SetEvent(handle: isize) -> i32;
    fn WaitForSingleObject(handle: isize, milliseconds: u32) -> u32;
    fn CloseHandle(handle: isize) -> i32;
    fn GetLastError() -> u32;
}
struct Event(isize);
impl Drop for Event { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }

fn event_name(root: &Path) -> io::Result<Vec<u16>> {
    // Canonicalize only the parent: the root can be renamed during restoration.
    let parent = root.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput,"Profil sans parent"))?;
    let name = root.file_name().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput,"Profil sans nom"))?;
    let canonical = parent.canonicalize()?.join(name);
    let hash = Sha256::digest(canonical.to_string_lossy().to_lowercase().as_bytes());
    Ok(format!("Local\\GameDraw.ProfileWake.{hash:x}").encode_utf16().chain(Some(0)).collect())
}

/// Do not treat general I/O or permission errors as another running instance.
pub fn is_contention(error: &io::Error) -> bool { matches!(error.raw_os_error(), Some(32 | 33)) }

/// Create while the profile lease is held. Reject a pre-existing event, rather than
/// silently listening to a foreign/stale object. A startup wake is retained by the OS.
pub struct Activation(Event);
impl Activation {
    pub fn create(root: &Path) -> io::Result<Self> {
        let name = event_name(root)?;
        let handle = unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) };
        let error = unsafe { GetLastError() } as i32;
        if handle == 0 { return Err(io::Error::from_raw_os_error(error)); }
        let event = Event(handle);
        if error == ERROR_ALREADY_EXISTS { return Err(io::Error::from_raw_os_error(error)); }
        Ok(Self(event))
    }

    /// Block on one kernel event, dispatch UI work on Tauri's main thread only.
    /// A channel of capacity one coalesces bursts while the UI callback is pending.
    pub fn listen(self, app: AppHandle) -> io::Result<()> {
        thread::Builder::new().name("gamedraw-profile-wake".into()).spawn(move || {
            let pending = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let event = self.0;
            while unsafe { WaitForSingleObject(event.0, INFINITE) } == WAIT_OBJECT_0 {
                use std::sync::atomic::Ordering;
                if pending.swap(true, Ordering::AcqRel) { continue; }
                let flag = pending.clone();
                let handle = app.clone();
                if app.run_on_main_thread(move || {
                    use tauri::Manager;
                    // Never reopen a profile sealed by exit/restore/update.
                    if let Ok(status) = handle.state::<crate::persistence_guard::OperationGate>().status() {
                        if !status.sealed {
                            let _ = crate::logged(&handle, "instance-wake", crate::restore_tray_window(&handle));
                        }
                    }
                    flag.store(false, Ordering::Release);
                }).is_err() { break; }
            }
        })?;
        Ok(())
    }
}

/// A second process may arrive before the first has created its event.
/// Retry only a missing event, for at most 2 s; do not unlock or touch the profile.
pub fn signal(root: &Path) -> io::Result<()> {
    let name = event_name(root)?;
    let until = Instant::now() + Duration::from_secs(2);
    loop {
        let handle = unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr()) };
        if handle != 0 {
            let event = Event(handle);
            return if unsafe { SetEvent(event.0) } != 0 { Ok(()) } else { Err(io::Error::last_os_error()) };
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(ERROR_FILE_NOT_FOUND) || Instant::now() >= until { return Err(error); }
        thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn only_sharing_conflicts_trigger_wake() {
        for code in [32,33] { assert!(is_contention(&io::Error::from_raw_os_error(code))); }
        for code in [2,3,5,183] { assert!(!is_contention(&io::Error::from_raw_os_error(code))); }
    }
    #[test] fn profile_event_works_before_listener_and_auto_resets() {
        let root = std::env::temp_dir().join(format!("gd-wake-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let activation = Activation::create(&root).unwrap();
        assert!(Activation::create(&root).is_err());
        signal(&root).unwrap();
        assert_eq!(unsafe { WaitForSingleObject(activation.0.0, 0) },WAIT_OBJECT_0);
        assert_eq!(unsafe { WaitForSingleObject(activation.0.0, 0) },258);
        assert_ne!(event_name(&root).unwrap(),event_name(&root.with_extension("other")).unwrap());
    }
}
