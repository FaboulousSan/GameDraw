//! Isolated synchronous owner model; no network, installer or Tauri IPC.
use crate::{persistence_guard::{OperationGate, OperationGuard}, store::Session};
use serde_json::Value;
use std::sync::Arc;

pub struct Transfer { owner: Arc<()>, epoch: u64, _guard: OperationGuard }
pub struct Owner { identity: Arc<()>, session: Option<Session>, gate: OperationGate, epoch: u64, stopped: bool }
impl Owner {
    pub fn new(session: Session, gate: OperationGate)->Self { Self{identity:Arc::new(()),session:Some(session),gate,epoch:0,stopped:false} }
    fn live(&mut self)->Result<&mut Session,String> {
        if self.stopped {return Err("owner stopped".into());}
        self.session.as_mut().ok_or_else(||"owner closed".into())
    }
    fn invalidate(&mut self)->Result<(),String> {
        match self.epoch.checked_add(1) {Some(n)=>{self.epoch=n;Ok(())},None=>{self.stopped=true;Err("epoch exhausted".into())}}
    }
    pub fn begin_download(&mut self)->Result<Transfer,String> {
        let guard=self.gate.enter()?;
        let s=self.live()?;s.revalidate()?;
        if !s.permissions().1 {return Err("download not authorized".into());}
        Ok(Transfer{owner:self.identity.clone(),epoch:self.epoch,_guard:guard})
    }
    // All policy/context changes invalidate existing tickets BEFORE writing. A
    // failed revocation cannot leave an already-running transfer publishable.
    pub fn choose(&mut self,mode:&str)->Result<(),String> {self.invalidate()?;self.live()?.choose(mode,None)}
    pub fn context(&mut self,c:Value)->Result<(),String> {self.invalidate()?;self.live()?.reconcile(c)}
    pub fn patch_other(&mut self,p:&Value)->Result<(),String> {self.live()?.patch_other(p)}
    pub fn checkpoint(&mut self,t:&Transfer)->Result<(),String> {
        if !Arc::ptr_eq(&t.owner,&self.identity) || t.epoch!=self.epoch {return Err("stale transfer".into());}
        let s=self.live()?;s.revalidate()?;
        if !s.permissions().1 {return Err("download revoked".into());} Ok(())
    }
    // Future adapter must do only the final verified-artifact commit here,
    // not network work or installer execution. The exclusive mutable owner
    // makes the last permission check and this callback one serialized action.
    pub fn finish<T>(&mut self,t:Transfer,publish:impl FnOnce()->Result<T,String>)->Result<T,String> {
        self.checkpoint(&t)?;let result=publish();drop(t);result
    }
    pub fn hide(&self)->Result<(),String> {let _guard=self.gate.exclusive()?;if self.stopped {return Err("owner stopped".into());}Ok(())}
    // Controlled restore/reset/import: acquire exclusive before revocation;
    // persist manual, seal gate BEFORE the replacement, leave dirty even on
    // failure. Restart is required. The callback never executes if busy.
    pub fn replace_profile<T>(&mut self,replace:impl FnOnce()->Result<T,String>)->Result<T,String> {
        let guard=self.gate.exclusive()?;self.invalidate()?;
        self.live()?.choose("manual",None)?;
        guard.seal()?;self.stopped=true;
        replace()
    }
    pub fn quit(&mut self)->Result<(),String> {
        let guard=self.gate.exclusive()?;self.invalidate()?;self.stopped=true;
        guard.seal()?;
        self.session.take().ok_or("owner closed")?.close()
    }
}
