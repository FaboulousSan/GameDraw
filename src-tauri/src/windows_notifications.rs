//! Explicit Windows notification identity. No scripts, no elevation, no change
//! to Windows notification settings. The portable identity is opt-in only.
use crate::github_updates::update_runtime_edition;

#[cfg(windows)]
mod native {
    use std::{ffi::c_void, ptr, sync::Mutex};
    const PORTABLE_KEY: &str = "Software\\Classes\\AppUserModelId\\com.sensei.gamedraw.portable";
    pub const PORTABLE_ID: &str = "com.sensei.gamedraw.portable";
    pub const INSTALLED_ID: &str = "com.sensei.gamedraw";
    const DISPLAY: &str = "GameDraw (Portable)";
    const HKCU: isize = 0x80000001u32 as i32 as isize;
    const REG_SZ: u32 = 1;
    const RRF_RT_REG_SZ: u32 = 2;
    pub static IDENTITY: Mutex<()> = Mutex::new(());
    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(key: isize, sub: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut c_void, len: *mut u32) -> i32;
        fn RegSetKeyValueW(key: isize, sub: *const u16, value: *const u16, kind: u32, data: *const c_void, len: u32) -> i32;
        fn RegDeleteKeyW(key: isize, sub: *const u16) -> i32;
    }
    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
    fn registry_error(code: i32) -> String { format!("Windows notification identity: Win32 {code}") }
    pub fn registered() -> Result<bool, String> {
        let mut data = [0u16; 128];
        let mut len = (data.len() * 2) as u32;
        let code = unsafe { RegGetValueW(HKCU, wide(PORTABLE_KEY).as_ptr(), wide("DisplayName").as_ptr(), RRF_RT_REG_SZ, ptr::null_mut(), data.as_mut_ptr().cast(), &mut len) };
        match code {
            2 | 3 => Ok(false),
            0 => {
                let expected = wide(DISPLAY);
                if len as usize == expected.len() * 2 && data[..expected.len()] == expected[..] { Ok(true) }
                else { Err("Portable notification identity already exists with unexpected metadata.".into()) }
            }
            other => Err(registry_error(other)),
        }
    }
    pub fn configure(enable: bool) -> Result<(), String> {
        let present = registered()?;
        if present == enable { return Ok(()); }
        let code = if enable {
            let display = wide(DISPLAY);
            unsafe { RegSetKeyValueW(HKCU, wide(PORTABLE_KEY).as_ptr(), wide("DisplayName").as_ptr(), REG_SZ, display.as_ptr().cast(), (display.len() * 2) as u32) }
        } else {
            // Only our dedicated portable sender; never installed identity or policy.
            unsafe { RegDeleteKeyW(HKCU, wide(PORTABLE_KEY).as_ptr()) }
        };
        if code != 0 && !( !enable && (code == 2 || code == 3)) { return Err(registry_error(code)); }
        if registered()? != enable { return Err("Portable notification identity verification failed.".into()); }
        Ok(())
    }
    pub fn status(edition: &str) -> Result<&'static str, String> {
        match edition {
            "msi" | "nsis" => Ok("installed"),
            "portable" | "unknown" => Ok(if registered()? { "portable-ready" } else { "portable-unregistered" }),
            _ => Ok("development"),
        }
    }
    // Read the OS policy for the exact sender; no registry/policy changes.
    // RoInitialize is balanced on this blocking worker, including S_FALSE.
    #[link(name = "runtimeobject")]
    extern "system" {
        fn RoInitialize(init_type: u32) -> i32;
        fn RoUninitialize();
    }
    struct WinRtApartment;
    impl Drop for WinRtApartment {
        fn drop(&mut self) { unsafe { RoUninitialize() } }
    }
    fn sender_policy(id: &str) -> Result<&'static str, String> {
        use windows::{core::HSTRING, UI::Notifications::ToastNotificationManager};
        let hr = unsafe { RoInitialize(1) }; // RO_INIT_MULTITHREADED
        if hr < 0 { return Err(format!("Windows notification policy: HRESULT 0x{:08X}", hr as u32)); }
        let _apartment = WinRtApartment;
        let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(id))
            .map_err(|e| format!("Windows notification notifier: {e}"))?;
        let setting = notifier.Setting().map_err(|e| format!("Windows notification policy: {e}"))?;
        Ok(super::policy_label(setting.0))
    }
    pub fn policy(edition: &str) -> Result<&'static str, String> {
        let _guard = IDENTITY.lock().map_err(|_| "Notification identity unavailable.")?;
        match status(edition)? {
            "installed" => sender_policy(INSTALLED_ID),
            "portable-ready" => sender_policy(PORTABLE_ID),
            _ => Ok("not-ready"),
        }
    }
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(hwnd: isize, operation: *const u16, file: *const u16, parameters: *const u16, directory: *const u16, show: i32) -> isize;
    }
    pub fn open_settings() -> Result<(), String> {
        let result = unsafe { ShellExecuteW(0, wide("open").as_ptr(), wide("ms-settings:notifications").as_ptr(), ptr::null(), ptr::null(), 1) };
        if result > 32 { Ok(()) } else { Err(format!("Windows notification settings: ShellExecute {result}")) }
    }
    pub fn send(edition: &str, title: &str, body: &str) -> Result<(), String> {
        let _guard = IDENTITY.lock().map_err(|_| "Notification identity unavailable.")?;
        let id = match status(edition)? {
            "installed" => INSTALLED_ID,
            "portable-ready" => PORTABLE_ID,
            _ => return Err("Windows notification sender is not registered.".into()),
        };
        if let Ok(setting) = sender_policy(id) {
            if setting.starts_with("blocked-") { return Err(format!("Windows notification blocked: {setting}")); }
        }
        // Same notify-rust dependency already used by Tauri. Unlike the plugin
        // 2.3.3 desktop wrapper, return the actual native send result to IPC.
        notify_rust::Notification::new().app_id(id).summary(title).body(body).show()
            .map(|_| ()).map_err(|e| format!("Windows notification: {e}"))
    }
}

#[cfg(any(windows, test))]
fn policy_label(value: i32) -> &'static str {
    match value {
        0 => "enabled", 1 => "blocked-app", 2 => "blocked-user",
        3 => "blocked-policy", 4 => "blocked-manifest", _ => "unknown",
    }
}

#[tauri::command]
pub async fn windows_notification_policy() -> Result<&'static str, String> {
    #[cfg(windows)] {
        tauri::async_runtime::spawn_blocking(|| native::policy(update_runtime_edition()))
            .await.map_err(|e| e.to_string())?
    }
    #[cfg(not(windows))] { Ok("not-ready") }
}

#[tauri::command]
pub fn windows_notification_open_settings() -> Result<(), String> {
    #[cfg(windows)] { native::open_settings() }
    #[cfg(not(windows))] { Err("Windows only.".into()) }
}

fn clean_text(value: &str, limit: usize) -> String {
    value.chars().filter(|c| !c.is_control() || *c == '\n').take(limit).collect::<String>().trim().to_owned()
}

#[tauri::command]
pub fn windows_notification_status() -> Result<&'static str, String> {
    #[cfg(windows)] { native::status(update_runtime_edition()) }
    #[cfg(not(windows))] { Ok("unsupported") }
}

#[tauri::command]
pub fn windows_notification_configure(enable: bool) -> Result<&'static str, String> {
    #[cfg(windows)] {
        let edition = update_runtime_edition();
        if !matches!(edition, "portable" | "unknown") { return Err("Only portable identity can be configured.".into()); }
        let _guard = native::IDENTITY.lock().map_err(|_| "Notification identity unavailable.")?;
        native::configure(enable)?;
        native::status(edition)
    }
    #[cfg(not(windows))] { let _ = enable; Err("Windows only.".into()) }
}

#[tauri::command]
pub async fn windows_notification_send(title: String, body: String) -> Result<(), String> {
    let title = clean_text(&title, 120);
    let body = clean_text(&body, 420);
    if title.is_empty() || body.is_empty() { return Err("Empty notification.".into()); }
    #[cfg(windows)] {
        tauri::async_runtime::spawn_blocking(move || native::send(update_runtime_edition(), &title, &body))
            .await.map_err(|e| e.to_string())?
    }
    #[cfg(not(windows))] { Err("Windows only.".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn policy_values_are_not_guesses() {
        assert_eq!((0..=4).map(policy_label).collect::<Vec<_>>(), vec!["enabled", "blocked-app", "blocked-user", "blocked-policy", "blocked-manifest"]);
        assert_eq!(policy_label(99), "unknown");
    }
    #[test]
    fn notification_text_bounded_and_controls_removed() {
        assert_eq!(clean_text("  GameDraw\0\r\n🎮  ", 40), "GameDraw\n🎮");
        assert_eq!(clean_text(&"🎮".repeat(500), 120).chars().count(), 120);
        assert!(clean_text("\0\n", 120).is_empty());
    }
}
