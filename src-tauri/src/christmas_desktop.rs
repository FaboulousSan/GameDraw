//! One dedicated, opt-in shortcut. No registry/cache changes or installer shortcut edits.
#[cfg(windows)]
pub fn sync(app: &tauri::AppHandle, enabled: bool, festive: bool, dark: bool) -> Result<String, String> {
    use std::{fs, os::windows::process::CommandExt, process::Command};
    use tauri::Manager;
    let root = app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("seasonal-shortcut");
    if !enabled && !root.exists() { return Ok("not-managed".into()); }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let (name, bytes): (&str, &[u8]) = match (festive && enabled, dark) {
        (true, true) => ("christmas-dark.ico", include_bytes!("../icons/christmas/dark.ico")),
        (true, false) => ("christmas-light.ico", include_bytes!("../icons/christmas/light.ico")),
        (false, true) => ("classic-dark.ico", include_bytes!("../icons/icon-dark.ico")),
        (false, false) => ("classic-light.ico", include_bytes!("../icons/icon-light.ico")),
    };
    let icon = root.join(name);
    if let Ok(meta) = fs::symlink_metadata(&icon) {
        if !meta.is_file() || meta.file_type().is_symlink() { return Err("Unsafe icon path".into()); }
    }
    if fs::read(&icon).ok().as_deref() != Some(bytes) { fs::write(&icon, bytes).map_err(|e| e.to_string())?; }
    let system = std::env::var_os("SystemRoot").ok_or("SystemRoot unavailable")?;
    let powershell = std::path::PathBuf::from(system).join("System32/WindowsPowerShell/v1.0/powershell.exe");
    // Fixed script; no interpolation of paths or user input into executable code.
    let script = r#"
$ErrorActionPreference = 'Stop'
$w = New-Object -ComObject WScript.Shell
$desktop = $w.SpecialFolders.Item('Desktop')
if ([string]::IsNullOrWhiteSpace($desktop) -or !(Test-Path -LiteralPath $desktop -PathType Container)) { throw 'Desktop unavailable' }
$link = Join-Path $desktop 'GameDraw - Custom icon.lnk'
$exists = Test-Path -LiteralPath $link
if (!$exists -and $env:GD_SEASON_ENABLE -ne '1') { 'not-managed'; exit 0 }
if ($exists) {
  $item = Get-Item -LiteralPath $link -Force
  if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Unsafe shortcut path' }
}
$s = $w.CreateShortcut($link)
$marker = 'GameDraw managed seasonal shortcut v1'
if ($exists -and ($s.Description -cne $marker -or $s.TargetPath -ine $env:GD_SEASON_EXE -or $s.Arguments -ne '')) { throw 'Existing shortcut is not owned by this installation' }
$location = $env:GD_SEASON_ICON + ',0'
if ($exists -and $s.IconLocation -eq $location) { 'unchanged'; exit 0 }
$s.TargetPath = $env:GD_SEASON_EXE
$s.WorkingDirectory = Split-Path -LiteralPath $env:GD_SEASON_EXE
$s.Description = $marker
$s.IconLocation = $location
$s.Save()
'updated'
"#;
    let output = Command::new(powershell).args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", script])
        .env("GD_SEASON_ENABLE", if enabled { "1" } else { "0" })
        .env("GD_SEASON_EXE", exe).env("GD_SEASON_ICON", icon)
        .creation_flags(0x08000000).output().map_err(|e| e.to_string())?;
    if !output.status.success() { return Err(format!("Desktop shortcut: {}", String::from_utf8_lossy(&output.stderr).trim())); }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
#[cfg(not(windows))]
pub fn sync(_: &tauri::AppHandle, _: bool, _: bool, _: bool) -> Result<String, String> { Ok("unsupported".into()) }
