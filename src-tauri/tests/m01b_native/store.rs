//! Native staging only. Reuses the real InstanceLease; no Tauri commands/network.
use crate::{persistence_guard::InstanceLease, policy};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs::{self, File, OpenOptions}, io::{self, Write}, path::{Path, PathBuf}, sync::atomic::{AtomicU64, Ordering}};
static NEXT: AtomicU64 = AtomicU64::new(0);
const DIRTY: &[u8] = b"gamedraw-update-session-v1:dirty\n";
const CLEAN: &[u8] = b"gamedraw-update-session-v1:clean\n";
const BOUND: &str = "gamedraw-update-session-v2:clean:";
fn bound(bytes: &[u8]) -> Vec<u8> { format!("{BOUND}{:x}\n", Sha256::digest(bytes)).into_bytes() }
fn valid_bound(bytes: &[u8]) -> bool {
    let Ok(s)=std::str::from_utf8(bytes) else {return false;};
    let Some(hash)=s.strip_prefix(BOUND).and_then(|s|s.strip_suffix('\n')) else {return false;};
    hash.len()==64 && hash.bytes().all(|b|b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn sibling(root: &Path, suffix: &str) -> PathBuf {
    let mut name=std::ffi::OsString::from("."); name.push(root.file_name().unwrap()); name.push(suffix); root.with_file_name(name)
}
fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() && !m.file_type().is_symlink()=>fs::read(path).map(Some),
        Ok(_)=>Err(io::Error::new(io::ErrorKind::InvalidData,"not a regular file")),
        Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(None), Err(e)=>Err(e),
    }
}
#[cfg(windows)]
fn replace_file(from: &Path,to: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name="kernel32")]
    extern "system" { fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32; }
    let wide=|p: &Path| p.as_os_str().encode_wide().chain(Some(0)).collect::<Vec<_>>();
    let a=wide(from); let b=wide(to);
    if unsafe { MoveFileExW(a.as_ptr(),b.as_ptr(),0x1 | 0x8) }==0 { return Err(io::Error::last_os_error()); }
    Ok(())
}
#[cfg(unix)]
fn replace_file(from: &Path,to: &Path) -> io::Result<()> {
    fs::rename(from,to)?; File::open(to.parent().unwrap())?.sync_all()
}
#[cfg(not(any(unix,windows)))]
fn replace_file(_: &Path,_: &Path)->io::Result<()> { Err(io::Error::new(io::ErrorKind::Unsupported,"unsupported platform")) }
fn atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    for _ in 0..64 {
        let mut name=path.file_name().unwrap().to_os_string();
        name.push(format!(".stage-{}-{}.tmp",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
        let tmp=path.with_file_name(name);
        let mut f=match OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(f)=>f,Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>continue,Err(e)=>return Err(e),
        };
        let result=f.write_all(bytes).and_then(|_|f.sync_all()); drop(f);
        let result=result.and_then(|_|replace_file(&tmp,path));
        if result.is_err() { let _=fs::remove_file(&tmp); } return result;
    } Err(io::Error::new(io::ErrorKind::AlreadyExists,"temp collision"))
}
fn err(e: impl std::fmt::Display)->String { e.to_string() }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecoveryReason { None, Dirty, LegacySeal, MissingSeal, ChangedConfig }
pub struct Session {
    _lease: InstanceLease, config: PathBuf, marker: PathBuf, current: Value, context: Value, unsafe_session: bool, recovery: RecoveryReason,
}
impl Session {
    pub fn open(root: &Path, context: Value) -> Result<Self,String> {
        // Tests create roots explicitly. Future runtime must reuse the already-held lease,
        // rather than reacquire it, and reject aliased/replaced roots during operation.
        let root=fs::canonicalize(root).map_err(err)?;
        let lease=InstanceLease::acquire(&root).map_err(err)?;
        let marker=sibling(&root,"-update-session-v1");
        let previous=read(&marker).map_err(err)?;
        let unclean=match previous.as_deref() { None=>false,Some(x) if x==CLEAN || x==DIRTY=>true,Some(x) if valid_bound(x)=>false,_=>return Err("invalid journal".into()) };
        atomic(&marker,DIRTY).map_err(err)?;
        let config=root.join("config.json");
        let raw=read(&config).map_err(err)?;
        if unclean && raw.is_none() { return Err("unclean session without config; explicit recovery required".into()); }
        let p: Value=match &raw { Some(bytes)=>serde_json::from_slice(bytes).map_err(err)?,None=>serde_json::json!({}) };
        // A clean seal authenticates neither the user nor the disk: it only binds
        // the cooperative owner's last close to the exact configuration bytes.
        let mismatch=match previous.as_deref() {
            None=>p.get("updatesPolicy").is_some(),
            Some(x) if valid_bound(x)=>raw.as_ref().map(|b|bound(b).as_slice()!=x).unwrap_or(true),
            _=>false,
        };
        if mismatch && raw.is_none() { return Err("bound profile missing; explicit recovery required".into()); }
        let recovery=match previous.as_deref() {
            Some(x) if x==DIRTY=>RecoveryReason::Dirty,
            Some(x) if x==CLEAN=>RecoveryReason::LegacySeal,
            None if mismatch=>RecoveryReason::MissingSeal,
            Some(_) if mismatch=>RecoveryReason::ChangedConfig,
            _=>RecoveryReason::None,
        };
        let next=policy::reconcile(&p,&context,unclean || mismatch)?;
        // Back up exact original bytes once, before the first schema migration.
        // Sibling survives a data-directory replacement; never overwritten.
        if p.get("updatesPolicy").is_none() {
            if let Some(bytes)=&raw {
                let backup=sibling(&root,"-update-migration-v1.bak");
                if read(&backup).map_err(err)?.is_none() { atomic(&backup,bytes).map_err(err)?; }
            }
        }
        if next!=p { atomic(&config,&serde_json::to_vec_pretty(&next).map_err(err)?).map_err(err)?; }
        Ok(Self{_lease:lease,config,marker,current:next,context,unsafe_session:false,recovery})
    }
    pub fn recovery_reason(&self)->RecoveryReason {self.recovery}
    pub fn permissions(&self)->(bool,bool,bool) {
        if self.unsafe_session || !matches!(read(&self.marker), Ok(Some(ref x)) if x.as_slice()==DIRTY) { return (false,false,false); }
        let actual=read(&self.config).ok().flatten().and_then(|b|serde_json::from_slice::<Value>(&b).ok());
        if actual.as_ref()!=Some(&self.current) {return (false,false,false);}
        match policy::inspect(&self.current,&self.context) {
            Ok(p)=>(p["mode"]!="manual",p["mode"]=="download",false),Err(_)=>(false,false,false),
        }
    }
    fn commit(&mut self, next: Result<Value,String>) -> Result<(),String> {
        if self.unsafe_session { return Err("unsafe session; restart required".into()); }
        let result=next.and_then(|p| {
            if read(&self.marker).map_err(err)?.as_deref()!=Some(DIRTY) {return Err("journal changed".into());}
            // Detect stale/external writes: never overwrite data from another owner.
            let raw=read(&self.config).map_err(err)?.ok_or("missing config")?;
            let actual: Value=serde_json::from_slice(&raw).map_err(err)?;
            if actual!=self.current { return Err("config changed outside owner".into()); }
            if p!=self.current { atomic(&self.config,&serde_json::to_vec_pretty(&p).map_err(err)?).map_err(err)?; }
            self.current=p; Ok(())
        }); if result.is_err() { self.unsafe_session=true; } result
    }
    pub fn revalidate(&mut self)->Result<(),String> { self.commit(Ok(self.current.clone())) }
    pub fn choose(&mut self,mode: &str,suppress: Option<bool>)->Result<(),String> {
        self.commit(policy::choose(&self.current,&self.context,mode,suppress))
    }
    pub fn reconcile(&mut self,context: Value)->Result<(),String> {
        let result=self.commit(policy::reconcile(&self.current,&context,false));
        self.context=context; result
    }
    /// Example of a shared config owner: other settings cannot replace Update fields.
    pub fn patch_other(&mut self, patch: &Value)->Result<(),String> {
        let next=(|| {
            let fields=patch.as_object().ok_or("invalid patch")?;
            let mut next=self.current.clone();
            for (key,value) in fields {
                if key.starts_with("updates") || key=="updatePromptSuppressed" { return Err("reserved update field".into()); }
                next[key.as_str()]=value.clone();
            }
            Ok(next)
        })();
        self.commit(next)
    }
    pub fn close(mut self)->Result<(),String> {
        // Ownership is retained through the final validation/commit. Drop alone is unclean.
        self.commit(Ok(self.current.clone()))?;
        if read(&self.marker).map_err(err)?.as_deref()!=Some(DIRTY) { return Err("journal changed".into()); }
        let raw=read(&self.config).map_err(err)?.ok_or("missing config")?;
        if serde_json::from_slice::<Value>(&raw).map_err(err)?!=self.current {return Err("config changed at close".into());}
        atomic(&self.marker,&bound(&raw)).map_err(err)
    }
}
