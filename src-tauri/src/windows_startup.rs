//! Opt-in per-user Windows Run registration. Never writes on read or startup.
#[cfg(windows)]
mod native {
    use std::{ffi::c_void, ptr, sync::Mutex};
    type Hkey = isize;
    const HKCU: Hkey = 0x80000001u32 as i32 as isize;
    const KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    const NAME: &str = "GameDraw.com.sensei.gamedraw";
    const QUERY: u32 = 1;
    const SET: u32 = 2;
    const REG_SZ: u32 = 1;
    const NOT_FOUND: i32 = 2;
    static LOCK: Mutex<()> = Mutex::new(());
    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(key: Hkey, sub: *const u16, options: u32, access: u32, out: *mut Hkey) -> i32;
        fn RegCreateKeyExW(key: Hkey, sub: *const u16, reserved: u32, class: *mut u16, options: u32, access: u32, security: *const c_void, out: *mut Hkey, disposition: *mut u32) -> i32;
        fn RegCloseKey(key: Hkey) -> i32;
        fn RegQueryValueExW(key: Hkey, name: *const u16, reserved: *mut u32, kind: *mut u32, data: *mut u8, size: *mut u32) -> i32;
        fn RegSetValueExW(key: Hkey, name: *const u16, reserved: u32, kind: u32, data: *const u8, size: u32) -> i32;
        fn RegDeleteValueW(key: Hkey, name: *const u16) -> i32;
    }
    struct Key(Hkey);
    impl Drop for Key { fn drop(&mut self) { unsafe { RegCloseKey(self.0); } } }
    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
    fn error(code: i32) -> String { format!("Windows registry error ({code})") }
    fn expected() -> Result<Vec<u16>, String> {
        let exe = std::env::current_exe().map_err(|_| "Executable path unavailable".to_string())?;
        let path = exe.to_str().ok_or("Executable path is not representable")?;
        if !exe.is_absolute() || !exe.is_file() || path.contains('"') || path.contains('\0') { return Err("Invalid executable path".into()); }
        let command = wide(&format!("\"{path}\""));
        if command.len() > 260 { return Err("Windows Run command exceeds 260 characters".into()); }
        Ok(command)
    }
    fn open(access: u32, create: bool) -> Result<Option<Key>, String> {
        let mut out = 0;
        let sub = wide(KEY);
        let code = unsafe {
            if create { RegCreateKeyExW(HKCU, sub.as_ptr(), 0, ptr::null_mut(), 0, access, ptr::null(), &mut out, ptr::null_mut()) }
            else { RegOpenKeyExW(HKCU, sub.as_ptr(), 0, access, &mut out) }
        };
        match code { 0 => Ok(Some(Key(out))), NOT_FOUND if !create => Ok(None), _ => Err(error(code)) }
    }
    fn read(key: Option<&Key>, expected: &[u16]) -> Result<String, String> {
        let Some(key) = key else { return Ok("disabled".into()); };
        let mut kind = 0;
        let mut data = vec![0u16; 32768];
        let mut size = (data.len()*2) as u32;
        let code = unsafe { RegQueryValueExW(key.0, wide(NAME).as_ptr(), ptr::null_mut(), &mut kind, data.as_mut_ptr().cast(), &mut size) };
        if code == NOT_FOUND { return Ok("disabled".into()); }
        // ERROR_MORE_DATA: the existing registration is not our expected command.
        if code == 234 { return Ok("stale".into()); }
        if code != 0 { return Err(error(code)); }
        if kind != REG_SZ || size % 2 != 0 || size as usize > data.len()*2 { return Ok("stale".into()); }
        Ok(if !expected.is_empty() && &data[..size as usize/2] == expected { "enabled" } else { "stale" }.into())
    }
    pub fn status() -> Result<String, String> {
        let _lock = LOCK.lock().map_err(|_| "Registry operation unavailable")?;
        read(open(QUERY, false)?.as_ref(), &expected().unwrap_or_default())
    }
    pub fn set(enabled: bool) -> Result<String, String> {
        let _lock = LOCK.lock().map_err(|_| "Registry operation unavailable")?;
        let command = if enabled { expected()? } else { Vec::new() };
        let key = open(QUERY | SET, enabled)?;
        let Some(key) = key else { return Ok("disabled".into()); };
        let name = wide(NAME);
        let code = unsafe {
            if enabled { RegSetValueExW(key.0, name.as_ptr(), 0, REG_SZ, command.as_ptr().cast(), (command.len()*2) as u32) }
            else { RegDeleteValueW(key.0, name.as_ptr()) }
        };
        if code != 0 && !(code == NOT_FOUND && !enabled) { return Err(error(code)); }
        let result = read(Some(&key), &command)?;
        if result != (if enabled { "enabled" } else { "disabled" }) { return Err("Windows registration changed or could not be verified".into()); }
        Ok(result)
    }
}
#[tauri::command]
pub fn windows_startup_status() -> Result<String, String> {
    #[cfg(windows)] { native::status() }
    #[cfg(not(windows))] { Ok("unsupported".into()) }
}
#[tauri::command]
pub fn set_windows_startup(enabled: bool) -> Result<String, String> {
    #[cfg(windows)] { native::set(enabled) }
    #[cfg(not(windows))] { let _ = enabled; Err("Windows only".into()) }
}
