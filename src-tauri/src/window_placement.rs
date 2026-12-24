//! Machine-local window placement. No changes to the game profile or backup schema.
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};
use std::io::Read;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Placement {
    monitor_name: Option<String>,
    monitor_x: i32,
    monitor_y: i32,
    monitor_width: u32,
    monitor_height: u32,
    // Logical pixels relative to the selected display; negative desktop origins are valid.
    x: f64, y: f64, width: f64, height: f64,
    maximized: bool,
}

#[derive(Clone, Debug)]
struct Display {
    name: Option<String>, x: i32, y: i32, width: u32, height: u32, scale: f64,
    work_x: i32, work_y: i32, work_width: u32, work_height: u32,
}
fn display(m: &tauri::window::Monitor) -> Display {
    let area = m.work_area();
    Display { name: m.name().map(|s| s.to_string()), x: m.position().x, y: m.position().y,
        width: m.size().width, height: m.size().height, scale: m.scale_factor(),
        work_x: area.position.x, work_y: area.position.y, work_width: area.size.width, work_height: area.size.height }
}
fn valid(p: &Placement) -> bool {
    [p.x,p.y,p.width,p.height].iter().all(|v| v.is_finite() && v.abs() <= 100_000.0)
        && p.width > 0.0 && p.height > 0.0 && p.monitor_width > 0 && p.monitor_height > 0
}
fn matching(p: &Placement, screens: &[Display]) -> Option<usize> {
    // Prefer exact identity and geometry, then a unique display name (DPI/resolution change).
    if let Some(i) = screens.iter().position(|m| m.name == p.monitor_name && m.x == p.monitor_x && m.y == p.monitor_y && m.width == p.monitor_width && m.height == p.monitor_height) { return Some(i); }
    let name = p.monitor_name.as_ref()?;
    let mut same = screens.iter().enumerate().filter(|(_,m)| m.name.as_ref() == Some(name));
    let (i, _) = same.next()?;
    if same.next().is_none() { Some(i) } else { None }
}
fn work_area(m:&Display)->(i32,i32,u32,u32) {
    if m.work_width > 0 && m.work_height > 0 {
        (m.work_x,m.work_y,m.work_width,m.work_height)
    } else { (m.x,m.y,m.width,m.height) }
}
fn geometry(m: &Display, p: Option<&Placement>) -> (i32,i32,u32,u32) {
    let scale = if m.scale.is_finite() && m.scale > 0.0 { m.scale } else { 1.0 };
    // Use the OS work area (taskbars excluded), with a small margin for repairs.
    let (ax,ay,aw,ah) = work_area(m);
    // A valid normal rectangle is restored exactly, including snapped edges.
    if let Some(p) = p {
        let (x,y,w,h) = (m.x as f64+p.x*scale,m.y as f64+p.y*scale,p.width*scale,p.height*scale);
        if w >= (380.0*scale).min(aw as f64) && h >= (500.0*scale).min(ah as f64)
            && x >= ax as f64 && y >= ay as f64 && x+w <= ax as f64+aw as f64 && y+h <= ay as f64+ah as f64 {
            return (x.round() as i32,y.round() as i32,w.round() as u32,h.round() as u32);
        }
    }
    let inset_x = (8.0 * scale).min(aw as f64 / 8.0);
    let inset_y = (8.0 * scale).min(ah as f64 / 8.0);
    let max_w = (aw as f64 - 2.0*inset_x).max(1.0);
    let max_h = (ah as f64 - 2.0*inset_y).max(1.0);
    let w = (p.map_or(1200.0, |p| p.width) * scale).clamp((380.0*scale).min(max_w), max_w);
    let h = (p.map_or(760.0, |p| p.height) * scale).clamp((500.0*scale).min(max_h), max_h);
    let x = p.map_or(ax as f64+(aw as f64-w)/2.0, |p| m.x as f64+p.x*scale).clamp(ax as f64+inset_x, ax as f64+inset_x.max(aw as f64-inset_x-w));
    let y = p.map_or(ay as f64+(ah as f64-h)/2.0, |p| m.y as f64+p.y*scale).clamp(ay as f64+inset_y, ay as f64+inset_y.max(ah as f64-inset_y-h));
    (x.round() as i32, y.round() as i32, w.round() as u32, h.round() as u32)
}
fn path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    app.path().app_local_data_dir().map(|p| p.join("window-placement-v1.json")).map_err(|e| e.to_string())
}
fn read(app: &AppHandle) -> Option<Placement> {
    let file = std::fs::File::open(path(app).ok()?).ok()?;
    let mut bytes = Vec::new();
    file.take(4097).read_to_end(&mut bytes).ok()?;
    decode_placement(&bytes)
}
fn decode_placement(bytes:&[u8])->Option<Placement> {
    if bytes.len() > 4096 { return None; }
    let p: Placement = serde_json::from_slice(bytes).ok()?;
    valid(&p).then_some(p)
}
fn err(e: tauri::Error) -> String { e.to_string() }

#[derive(Clone, Debug)]
pub struct RestorePlan {
    monitor: Display,
    bounds: (i32,i32,u32,u32),
    maximized: bool,
}
fn apply_geometry(window: &WebviewWindow, (x,y,w,h): (i32,i32,u32,u32)) -> Result<(),String> {
    // Move before and after resize to handle differing DPI between monitors.
    window.set_position(PhysicalPosition::new(x,y)).map_err(err)?;
    window.set_size(PhysicalSize::new(w,h)).map_err(err)?;
    window.set_position(PhysicalPosition::new(x,y)).map_err(err)?;
    Ok(())
}
fn same_display(a:&Display,b:&Display)->bool {
    a.name==b.name && a.x==b.x && a.y==b.y && a.width==b.width && a.height==b.height
        && (a.scale-b.scale).abs()<=0.01 && work_area(a)==work_area(b)
}
fn bounds_close(actual:(i32,i32,u32,u32), expected:(i32,i32,u32,u32))->bool {
    let (ax,ay,aw,ah)=actual; let (ex,ey,ew,eh)=expected;
    (i64::from(ax)-i64::from(ex)).abs()<=2 && (i64::from(ay)-i64::from(ey)).abs()<=2 && aw.abs_diff(ew)<=2 && ah.abs_diff(eh)<=2
}
fn verifies(window:&WebviewWindow, plan:&RestorePlan)->Result<bool,String> {
    let Some(m)=window.current_monitor().map_err(err)?.as_ref().map(display) else {return Ok(false);};
    let pos=window.outer_position().map_err(err)?;
    let size=window.inner_size().map_err(err)?;
    Ok(same_display(&m,&plan.monitor) && bounds_close((pos.x,pos.y,size.width,size.height),plan.bounds))
}
pub fn restore(app: &AppHandle, window: &WebviewWindow) -> Result<Option<RestorePlan>, String> {
    let screens: Vec<_> = window.available_monitors().map_err(err)?.iter().map(display).collect();
    let saved = read(app);
    let matched = saved.as_ref().and_then(|p| matching(p, &screens));
    let primary = window.primary_monitor().map_err(err)?.as_ref().map(display);
    let fallback = primary.as_ref().or_else(|| screens.first());
    let Some(m) = matched.map(|i| &screens[i]).or(fallback) else { return Ok(None); };
    let p = if matched.is_some() { saved.as_ref() } else { None };
    let bounds=geometry(m,p);
    apply_geometry(window,bounds)?;
    // Defer maximizing until the window is explicitly shown: a tray launch
    // must not accidentally show a hidden maximized window.
    Ok(Some(RestorePlan {monitor:m.clone(),bounds,maximized:p.is_some_and(|p| p.maximized)}))
}

// Machine-local state; no business-data writes and no background timer.
#[derive(Default)]
struct PlacementTracker {
    ready: bool,
    plan: Option<RestorePlan>,
    normal: Option<Placement>,
    latest: Option<Placement>,
    persisted: Option<Placement>,
    last_attempt: Option<Instant>,
}
static TRACKER: Mutex<PlacementTracker> = Mutex::new(PlacementTracker {
    ready:false, plan:None, normal:None, latest:None, persisted:None, last_attempt:None,
});
const CHECKPOINT_INTERVAL: Duration = Duration::from_millis(1000);

pub fn initialize(app: &AppHandle, plan: Option<RestorePlan>) {
    let saved = read(app);
    if let Ok(mut state) = TRACKER.lock() {
        *state = PlacementTracker {ready:false,plan,normal:saved.clone().map(|mut p| {p.maximized=false;p}),
            latest:saved.clone(), persisted:saved,last_attempt:None};
    }
}
// If a startup tray stays hidden for hours, re-resolve the display on first show.
pub fn prepare_first_tray_show(app:&AppHandle,window:&WebviewWindow)->Result<(),String> {
    let ready=TRACKER.lock().map_err(|_| "Suivi fenêtre indisponible")?.ready;
    if ready {return Ok(());}
    match restore(app,window) {
        Ok(plan)=>{initialize(app,plan);Ok(())},
        Err(e)=>{initialize(app,None);let _=window.center();Err(e)},
    }
}
// Called only on first actual show. Later tray reopens retain the OS window state.
pub fn activate(app: &AppHandle, window: &WebviewWindow) -> Result<(),String> {
    let mut plan = {
        let state=TRACKER.lock().map_err(|_| "Suivi fenêtre indisponible")?;
        if state.ready { return Ok(()); }
        state.plan.clone()
    };
    // Read back the actual monitor, position and client size. Retry once;
    // never maximize an unverified window on an unexpected monitor.
    let checked = (|| -> Result<(),String> {
        if let Some(expected)=&plan {
            if !verifies(window,expected)? {
                // Monitor or work area can change between hidden creation and show.
                plan=restore(app,window)?;
                let confirmed=match &plan {Some(retry)=>verifies(window,retry)?,None=>false};
                if !confirmed {return Err("Position fenêtre non confirmée après une seconde tentative ; fenêtre normale conservée.".into());}
            }
        }
        Ok(())
    })();
    let pending = checked.is_ok() && plan.as_ref().is_some_and(|p|p.maximized);
    // Capture the restored normal rectangle before any maximize request.
    let normal = capture(window,None).ok().flatten();
    let result = if pending {
        (|| -> Result<(),String> {
            window.maximize().map_err(err)?;
            // Some window managers acknowledge the request asynchronously. If
            // already maximized, reject a confirmed wrong monitor immediately.
            if window.is_maximized().map_err(err)? {
                if let (Some(expected),Some(actual))=(plan.as_ref(),window.current_monitor().map_err(err)?.as_ref().map(display)) {
                    if !same_display(&actual,&expected.monitor) {
                        window.unmaximize().map_err(err)?;
                        apply_geometry(window,expected.bounds)?;
                        return Err("Maximisation déplacée vers un autre écran ; retour en fenêtre normale demandé.".into());
                    }
                }
            }
            Ok(())
        })()
    } else { Ok(()) };
    {
        let mut state=TRACKER.lock().map_err(|_| "Suivi fenêtre indisponible")?;
        state.ready=true;
        state.plan=None;
        if let Some(mut p) = normal {
            p.maximized = pending && result.is_ok();
            state.accept(p);
        }
    }
    checked?;
    // Keep desired maximized state until the next real window event. No extra
    // write on startup for an unchanged saved rectangle.
    if !pending { record(app,window,false)?; }
    result
}
// A window may be intentionally partially off-screen. Only repair it if no
// connected work area contains a usable part of its upper (drag) strip.
fn reachable(bounds: (i32,i32,u32,u32), screens: &[Display]) -> bool {
    let (x,y,w,h)=bounds;
    if w==0 || h==0 { return false; }
    screens.iter().any(|m| {
        let (ax,ay,aw,ah)=work_area(m);
        if aw==0 || ah==0 { return false; }
        let scale=if m.scale.is_finite() && m.scale>0.0 {m.scale} else {1.0};
        let strip=(48.0*scale).round().clamp(1.0,h as f64) as i64;
        let min_w=(96.0*scale).round().clamp(1.0,w.min(aw) as f64) as i64;
        let min_h=(20.0*scale).round().clamp(1.0,(strip as u32).min(ah) as f64) as i64;
        let left=i64::from(x).max(i64::from(ax));
        let right=(i64::from(x)+i64::from(w)).min(i64::from(ax)+i64::from(aw));
        let top=i64::from(y).max(i64::from(ay));
        let bottom=(i64::from(y)+strip).min(i64::from(ay)+i64::from(ah));
        right-left>=min_w && bottom-top>=min_h
    })
}
fn outer_bounds(window:&WebviewWindow)->Result<(i32,i32,u32,u32),String> {
    let pos=window.outer_position().map_err(err)?;
    let size=window.outer_size().map_err(err)?;
    Ok((pos.x,pos.y,size.width,size.height))
}
fn primary_or_first(window:&WebviewWindow,screens:&[Display])->Result<Display,String> {
    // Use a primary monitor only when it is also in the current enumeration.
    let usable=|m:&Display| {let (_,_,w,h)=work_area(m);w>0 && h>0};
    let primary=window.primary_monitor().ok().flatten().as_ref().map(display);
    primary.and_then(|m|screens.iter().find(|s|usable(s) && same_display(s,&m)).cloned())
        .or_else(||screens.iter().find(|s|usable(s)).cloned()).ok_or_else(||"Aucun écran disponible.".into())
}
fn rescue(app:&AppHandle,window:&WebviewWindow,explicit:bool)->Result<bool,String> {
    let screens:Vec<_>=window.available_monitors().map_err(err)?.iter().map(display).collect();
    // Never disturb a fullscreen window, and never guess during a minimized transition.
    if screens.is_empty() || window.is_fullscreen().map_err(err)? || window.is_minimized().map_err(err)?
        || !window.is_visible().map_err(err)? {return Ok(false);}
    if !explicit && reachable(outer_bounds(window)?,&screens) {return Ok(false);}
    let target=primary_or_first(window,&screens)?;
    let saved_normal={
        let mut state=TRACKER.lock().map_err(|_|"Suivi fenêtre indisponible")?;
        if !state.ready {return Ok(false);}
        state.ready=false;
        state.normal.clone()
    };
    // During repair no intermediate native move can replace a valid checkpoint.
    let result=(||->Result<Placement,String>{
        if window.is_maximized().map_err(err)? {
            window.unmaximize().map_err(err)?;
            if window.is_maximized().map_err(err)? {return Err("Restauration normale encore en cours ; réessaie.".into());}
        }
        let mut centered=saved_normal;
        if let Some(p)=centered.as_mut() {
            let scale=if target.scale.is_finite() && target.scale>0.0 {target.scale} else {1.0};
            let (ax,ay,aw,ah)=work_area(&target);
            p.x=(ax as f64-target.x as f64+(aw as f64-p.width*scale)/2.0)/scale;
            p.y=(ay as f64-target.y as f64+(ah as f64-p.height*scale)/2.0)/scale;
        }
        let plan=RestorePlan{bounds:geometry(&target,centered.as_ref()),monitor:target,maximized:false};
        apply_geometry(window,plan.bounds)?;
        if !verifies(window,&plan)? {
            apply_geometry(window,plan.bounds)?;
            if !verifies(window,&plan)? {return Err("Recentrage non confirmé par Windows.".into());}
        }
        let p=capture(window,None)?.ok_or("Position normale non confirmée.")?;
        if p.maximized || !reachable(outer_bounds(window)?,&screens) {
            return Err("Position normale inaccessible ou non confirmée.".into());
        }
        Ok(p)
    })();
    let mut state=TRACKER.lock().map_err(|_|"Suivi fenêtre indisponible")?;
    state.ready=true;
    let p=result?;
    state.accept(p.clone());
    if state.persisted.as_ref()!=Some(&p) {
        state.last_attempt=Some(Instant::now());
        crate::data::write_json(&path(app)?,&p)?;
        state.persisted=Some(p);
    }
    Ok(true)
}
/// Called after an actual tray/second-instance show, never from a drag event.
pub fn repair_unreachable(app:&AppHandle,window:&WebviewWindow)->Result<bool,String> {
    let status=app.state::<crate::persistence_guard::OperationGate>().status()?;
    if status.sealed || status.exclusive {return Ok(false);}
    rescue(app,window,false)
}
/// Explicit recovery action from Options. Business data and Run registry untouched.
pub fn recenter(app:&AppHandle,window:&WebviewWindow)->Result<bool,String> {
    rescue(app,window,true)
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct PlacementDiagnostic {
    display_count: usize,
    reachable: bool,
    maximized: bool,
    minimized: bool,
    fullscreen: bool,
    has_checkpoint: bool,
    pending_checkpoint: bool,
}
pub fn diagnostic(window:&WebviewWindow)->Result<PlacementDiagnostic,String> {
    let screens:Vec<_>=window.available_monitors().map_err(err)?.iter().map(display).collect();
    let minimized=window.is_minimized().map_err(err)?;
    let fullscreen=window.is_fullscreen().map_err(err)?;
    let maximized=window.is_maximized().map_err(err)?;
    let accessible=!minimized && reachable(outer_bounds(window)?,&screens);
    let state=TRACKER.lock().map_err(|_|"Suivi fenêtre indisponible")?;
    Ok(PlacementDiagnostic{display_count:screens.len(),reachable:accessible,maximized,minimized,fullscreen,
        has_checkpoint:state.persisted.is_some(),pending_checkpoint:state.latest.is_some() && state.latest!=state.persisted})
}

fn normal_for_maximized(m: &Display, old: Option<&Placement>) -> (f64,f64,f64,f64) {
    // Same monitor: keep the actual last normal rectangle. On another monitor
    // keep the logical dimensions but center the rectangle in its work area.
    let mut translated = old.cloned();
    if let Some(p) = translated.as_mut() {
        if matching(p, std::slice::from_ref(m)).is_none() {
            let scale = m.scale;
            let (ax,ay,aw,ah)=work_area(m);
            p.x = (ax as f64 - m.x as f64 + (aw as f64 - p.width*scale)/2.0)/scale;
            p.y = (ay as f64 - m.y as f64 + (ah as f64 - p.height*scale)/2.0)/scale;
        }
    }
    let (x,y,w,h) = geometry(m,translated.as_ref());
    ((x as f64-m.x as f64)/m.scale,(y as f64-m.y as f64)/m.scale,w as f64/m.scale,h as f64/m.scale)
}
fn plausible_normal(m:&Display,x:i32,y:i32,w:u32,h:u32)->bool {
    let (_,_,aw,ah)=work_area(m);
    // Minimized transitions can expose zero/sentinel rectangles before flags settle.
    if (w as f64)+2.0 < (380.0*m.scale).min(aw as f64) || (h as f64)+2.0 < (500.0*m.scale).min(ah as f64) {return false;}
    i64::from(x)+i64::from(w)>i64::from(m.x) && i64::from(y)+i64::from(h)>i64::from(m.y)
        && i64::from(x)<i64::from(m.x)+i64::from(m.width) && i64::from(y)<i64::from(m.y)+i64::from(m.height)
}
fn capture(window: &WebviewWindow, normal: Option<&Placement>) -> Result<Option<Placement>,String> {
    if window.is_minimized().map_err(err)? || !window.is_visible().map_err(err)? || window.is_fullscreen().map_err(err)? { return Ok(None); }
    let Some(m) = window.current_monitor().map_err(err)?.as_ref().map(display) else { return Ok(None); };
    let scale = m.scale;
    if !scale.is_finite() || scale <= 0.0 { return Ok(None); }
    // Moving between different-DPI screens can report an intermediate size.
    if (window.scale_factor().map_err(err)? - scale).abs() > 0.01 { return Ok(None); }
    let maximized = window.is_maximized().map_err(err)?;
    let (x,y,width,height) = if maximized {
        normal_for_maximized(&m,normal)
    } else {
        let pos = window.outer_position().map_err(err)?;
        let size = window.inner_size().map_err(err)?;
        if !plausible_normal(&m,pos.x,pos.y,size.width,size.height) {return Ok(None);}
        ((pos.x as f64-m.x as f64)/scale,(pos.y as f64-m.y as f64)/scale,size.width as f64/scale,size.height as f64/scale)
    };
    let p = Placement { monitor_name:m.name,monitor_x:m.x,monitor_y:m.y,monitor_width:m.width,monitor_height:m.height,x,y,width,height,maximized };
    Ok(valid(&p).then_some(p))
}
impl PlacementTracker {
    fn accept(&mut self, p: Placement) {
        // A maximized capture contains the previous normal bounds projected
        // onto its current monitor, not the maximized rectangle itself.
        let mut normal = p.clone(); normal.maximized = false;
        self.normal = Some(normal);
        self.latest = Some(p);
    }
    fn checkpoint_due(&self, now: Instant, force: bool) -> bool {
        self.latest.is_some() && self.latest != self.persisted &&
            (force || self.last_attempt.map_or(true, |last| now.saturating_duration_since(last)>=CHECKPOINT_INTERVAL))
    }
}
fn record(app: &AppHandle, window: &WebviewWindow, force: bool) -> Result<(),String> {
    // Never hold the mutex while querying native window APIs.
    let normal = {
        let state = TRACKER.lock().map_err(|_| "Suivi fenêtre indisponible")?;
        if !state.ready { return Ok(()); }
        state.normal.clone()
    };
    let sample = capture(window,normal.as_ref());
    let mut state = TRACKER.lock().map_err(|_| "Suivi fenêtre indisponible")?;
    if let Ok(Some(p)) = &sample { state.accept(p.clone()); }
    let now = Instant::now();
    if state.checkpoint_due(now,force) {
        state.last_attempt=Some(now);
        let p=state.latest.clone().expect("checkpoint requires a snapshot");
        crate::data::write_json(&path(app)?,&p)?;
        state.persisted=Some(p);
    }
    sample.map(|_| ())
}
// Moved/resized/DPI events update RAM immediately, with at most one disk
// checkpoint per second. Focus loss and authorized close flush the final state.
pub fn observe(app: &AppHandle, window: &WebviewWindow, focus_lost: bool) -> Result<(),String> {
    record(app,window,focus_lost)
}
pub fn save(app: &AppHandle, window: &WebviewWindow) -> Result<(),String> {
    record(app,window,true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn monitor(name: &str,x:i32,scale:f64) -> Display { Display {name:Some(name.into()),x,y:0,width:1920,height:1080,scale,work_x:x,work_y:0,work_width:1920,work_height:1040} }
    fn saved(m:&Display) -> Placement { Placement {monitor_name:m.name.clone(),monitor_x:m.x,monitor_y:m.y,monitor_width:m.width,monitor_height:m.height,x:100.0,y:100.0,width:1000.0,height:650.0,maximized:true} }
    #[test] fn reachable_on_secondary_negative_origin() {
        let screens=[monitor("main",0,1.0),monitor("left",-1920,1.25)];
        assert!(reachable((-1800,120,1100,800),&screens));
        assert!(!reachable((-1800,120,1100,800),&screens[..1]));
    }
    #[test] fn partially_visible_title_can_be_dragged_without_repair() {
        let m=monitor("main",0,1.0);
        assert!(reachable((-900,30,1000,700),std::slice::from_ref(&m)));
        assert!(!reachable((-950,30,1000,700),std::slice::from_ref(&m)));
        assert!(!reachable((100,-100,1000,700),std::slice::from_ref(&m)));
    }
    #[test] fn taskbar_and_empty_topology_do_not_count_as_reachable() {
        let mut m=monitor("main",0,1.0);m.work_y=60;m.work_height=980;
        assert!(!reachable((100,0,800,600),std::slice::from_ref(&m)));
        assert!(reachable((100,60,800,600),std::slice::from_ref(&m)));
        assert!(!reachable((100,60,800,600),&[]));
        assert!(!reachable((100,60,0,600),std::slice::from_ref(&m)));
    }
    #[test] fn vertical_screen_and_extreme_coordinates_safe() {
        let mut m=monitor("above",0,1.5);m.y=-1080;m.work_y=-1080;
        assert!(reachable((100,-900,1000,760),std::slice::from_ref(&m)));
        assert!(!reachable((i32::MIN,i32::MAX,1000,760),std::slice::from_ref(&m)));
    }
    #[test] fn negative_monitor_and_dpi() { let m=monitor("left",-1920,1.25); let p=saved(&m); assert_eq!(matching(&p,&[monitor("main",0,1.0),m.clone()]),Some(1)); assert_eq!(geometry(&m,Some(&p)),(-1795,125,1250,813)); }
    #[test] fn removed_or_ambiguous_monitor_not_selected() { let p=saved(&monitor("old",0,1.0)); assert_eq!(matching(&p,&[monitor("main",0,1.0)]),None); assert_eq!(matching(&p,&[monitor("old",1920,1.0),monitor("old",3840,1.0)]),None); }
    #[test] fn changed_resolution_clamps_saved_bounds() { let mut m=monitor("main",0,1.0); let mut p=saved(&m); m.width=800;m.height=600;m.work_width=800;m.work_height=560;p.x=1800.0;p.y=-200.0;p.width=2000.0;p.height=3000.0; assert_eq!(matching(&p,&[m.clone()]),Some(0)); assert_eq!(geometry(&m,Some(&p)),(8,8,784,544)); }
    #[test] fn taskbar_on_left_and_top() { let mut m=monitor("main",0,1.0); m.work_x=80;m.work_y=40;m.work_width=1840;m.work_height=1000;let mut p=saved(&m);p.x=0.0;p.y=0.0;assert_eq!(geometry(&m,Some(&p)),(88,48,1000,650)); }
    #[test] fn readback_requires_same_monitor_and_bounds() {let a=monitor("left",-1920,1.0);let b=monitor("right",0,1.0);assert!(!same_display(&a,&b));assert!(same_display(&a,&a.clone()));assert!(bounds_close((-1920,40,1200,760),(-1919,39,1202,758)));assert!(!bounds_close((-1920,40,1200,760),(0,40,1200,760)));assert!(!bounds_close((0,0,1200,760),(0,0,1200,764)));}
    #[test] fn vertical_monitor_and_scale_change() {let mut m=monitor("above",0,1.5);m.y=-1080;m.work_y=-1080;let mut p=saved(&m);p.height=550.0;assert_eq!(geometry(&m,Some(&p)),(150,-930,1500,825));let mut changed=m.clone();changed.scale=1.0;assert!(!same_display(&m,&changed));assert_eq!(matching(&p,&[changed.clone()]),Some(0));assert_eq!(geometry(&changed,Some(&p)),(100,-980,1000,550));}
    #[test] fn corrupted_or_oversized_placement_is_ignored() {let p=saved(&monitor("main",0,1.0));let raw=serde_json::to_vec(&p).unwrap();assert_eq!(decode_placement(&raw),Some(p));assert!(decode_placement(b"{bad").is_none());assert!(decode_placement(&vec![b' ';4097]).is_none());}
    #[test] fn transient_rectangles_not_accepted() {let m=monitor("left",-1920,1.0);assert!(plausible_normal(&m,-1800,40,1200,760));assert!(!plausible_normal(&m,-32000,-32000,1200,760));assert!(!plausible_normal(&m,-1800,40,1,1));assert!(!plausible_normal(&m,0,40,1200,760));}
    #[test] fn exact_snapped_edges_are_preserved() { let m=monitor("main",0,1.0); let mut p=saved(&m); p.x=0.0;p.y=0.0;p.width=960.0;p.height=1040.0;assert_eq!(geometry(&m,Some(&p)),(0,0,960,1040)); }
    #[test] fn maximized_after_move_preserves_last_normal_bounds() {let m=monitor("left",-1920,1.25);let p=saved(&m);assert_eq!(normal_for_maximized(&m,Some(&p)),(100.0,100.0,1000.0,650.4));}
    #[test] fn maximized_on_other_screen_transfers_logical_size() {let m=monitor("other",1920,1.0);let p=saved(&monitor("main",0,1.0));assert_eq!(normal_for_maximized(&m,Some(&p)),(460.0,195.0,1000.0,650.0));}
    #[test] fn tracker_skips_duplicate_writes_and_flushes_final_sample() {let t=Instant::now();let mut state=PlacementTracker::default();let p=saved(&monitor("main",0,1.0));state.accept(p.clone());assert!(state.checkpoint_due(t,false));state.persisted=Some(p.clone());state.last_attempt=Some(t);assert!(!state.checkpoint_due(t,true));let mut p2=p;p2.x=200.0;state.accept(p2);assert!(!state.checkpoint_due(t+Duration::from_millis(999),false));assert!(state.checkpoint_due(t+Duration::from_secs(1),false));assert!(state.checkpoint_due(t,true));}
    #[test] fn tracker_keeps_normal_geometry_through_maximization() {let mut s=PlacementTracker::default();let p=saved(&monitor("left",-1920,1.0));s.accept(p.clone());assert!(!s.normal.as_ref().unwrap().maximized);assert!(s.latest.as_ref().unwrap().maximized);assert_eq!(s.normal.as_ref().unwrap().width,p.width);}
    #[test] fn invalid_and_default() { let m=monitor("main",0,1.0);let mut p=saved(&m);p.width=f64::NAN;assert!(!valid(&p));assert_eq!(geometry(&m,None),(360,140,1200,760)); }
}
