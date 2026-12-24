export type StartupState = 'unknown'|'enabled'|'enabled-tray'|'disabled'|'stale'|'unsupported';
export interface StartupView {busy:boolean;state:StartupState;error:boolean}
export function createWindowsStartupController(options:{read:()=>Promise<string>;write:(enabled:boolean,minimized:boolean)=>Promise<string>;change:(view:StartupView)=>void}):{refresh:()=>Promise<void>;set:(enabled:boolean,minimized?:boolean)=>Promise<void>|undefined;dispose:()=>void};
