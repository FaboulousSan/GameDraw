//! Test target only. No runtime entrypoint. Executed by DEV-HUB Test/Release.
#[path = "../src/persistence_guard.rs"] mod persistence_guard;
#[path = "m01b_native/policy.rs"] mod policy;
#[path = "m01b_native/store.rs"] mod store;
use serde_json::{json,Value};
use std::{fs,path::PathBuf,process::{Command,Stdio},time::{Duration,Instant,SystemTime,UNIX_EPOCH},sync::atomic::{AtomicU64,Ordering}};
use store::Session;
#[path = "m01b_native/lifecycle.rs"] mod lifecycle;
use lifecycle::Owner;
use persistence_guard::OperationGate;
static NEXT:AtomicU64=AtomicU64::new(0);
struct Fixture { base:PathBuf, root:PathBuf }
impl Fixture {
    fn new(raw:Option<&[u8]>)->Self {
        let base=std::env::temp_dir().join(format!("gd-m01b-native-{}-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),NEXT.fetch_add(1,Ordering::Relaxed)));
        fs::create_dir(&base).unwrap(); let root=base.join("profile");fs::create_dir(&root).unwrap();
        if let Some(bytes)=raw {fs::write(root.join("config.json"),bytes).unwrap();} Self{base,root}
    }
    fn open(&self)->Session {Session::open(&self.root,context()).unwrap()}
    fn config(&self)->PathBuf {self.root.join("config.json")}
    fn marker(&self)->PathBuf {self.base.join(".profile-update-session-v1")}
    fn backup(&self)->PathBuf {self.base.join(".profile-update-migration-v1.bak")}
    fn value(&self)->Value {serde_json::from_slice(&fs::read(self.config()).unwrap()).unwrap()}
}
impl Drop for Fixture {fn drop(&mut self){let _=fs::remove_dir_all(&self.base);}}
fn context()->Value {json!({"repository":"FaboulousSan/GameDraw","channel":"stable","edition":"portable","exe":"C:\\GameDraw\\GameDraw.exe"})}
fn legacy()->Value {json!({"updatesAutoCheck":true,"updatesAutoDownload":true,"updatesConsentAnswered":true,"updatesEdition":"portable","updatesEditionExe":context()["exe"],"unrelated":{"keep":42}})}
fn fixture()->Fixture {Fixture::new(Some(&serde_json::to_vec_pretty(&legacy()).unwrap()))}
#[test] fn ts_rust_policy_vectors() {
    let rows:Value=serde_json::from_str(include_str!("m01b_native/policy-vectors.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let name=row["name"].as_str().unwrap();let p=&row["profile"];let c=&row["context"];
        let result=match row["operation"].as_str().unwrap() {
            "reconcile"=>policy::reconcile(p,c,false),"recover"=>policy::reconcile(p,c,true),
            "choose"=>policy::choose(p,c,row["mode"].as_str().unwrap(),row["suppress"].as_bool()), _=>panic!("unknown vector"),
        };
        if row["error"]==true {assert!(result.is_err(),"{name}");}else{assert_eq!(result.unwrap(),row["expected"],"{name}");}
    }
}
#[test] fn new_profile_is_manual() {let f=Fixture::new(None);let s=f.open();assert_eq!(s.permissions(),(false,false,false));assert!(!f.backup().exists());s.close().unwrap();}
#[test] fn backup_exact_and_clean_reopen() {let f=fixture();let bytes=fs::read(f.config()).unwrap();let s=f.open();assert_eq!(fs::read(f.backup()).unwrap(),bytes);assert_eq!(s.permissions(),(true,true,false));s.close().unwrap();let s=f.open();assert_eq!(s.permissions(),(true,true,false));s.close().unwrap();assert_eq!(fs::read(f.backup()).unwrap(),bytes);}
#[test] fn competing_owner_cannot_recover_live_marker() {let f=fixture();let s=f.open();let bytes=fs::read(f.config()).unwrap();assert!(Session::open(&f.root,context()).is_err());assert_eq!(fs::read(f.config()).unwrap(),bytes);s.close().unwrap();}
#[test] fn unclean_drop_revokes_old_grant() {let f=fixture();drop(f.open());let s=f.open();assert_eq!(s.permissions(),(false,false,false));assert_eq!(f.value()["unrelated"]["keep"],42);assert_eq!(f.value()["updatesAutoDownload"],false);s.close().unwrap();}
#[test] fn future_profile_preserved() {let f=Fixture::new(Some(br#"{"updatesPolicy":{"revision":99}}"#));let before=fs::read(f.config()).unwrap();assert!(Session::open(&f.root,context()).is_err());assert_eq!(fs::read(f.config()).unwrap(),before);assert!(f.marker().exists());assert!(!f.backup().exists());}
#[test] fn malformed_marker_preserved() {let f=fixture();fs::write(f.marker(),b"unknown").unwrap();let before=fs::read(f.config()).unwrap();assert!(Session::open(&f.root,context()).is_err());assert_eq!(fs::read(f.marker()).unwrap(),b"unknown");assert_eq!(fs::read(f.config()).unwrap(),before);}
#[test] fn external_change_latches_denial() {let f=fixture();let mut s=f.open();let mut p=f.value();p["other"]=json!(true);fs::write(f.config(),serde_json::to_vec(&p).unwrap()).unwrap();assert!(s.choose("manual",None).is_err());assert_eq!(s.permissions(),(false,false,false));assert!(s.close().is_err());let n=f.open();assert_eq!(n.permissions(),(false,false,false));assert_eq!(f.value()["other"],true);n.close().unwrap();}
#[test] fn context_change_persists_revocation() {let f=fixture();let mut s=f.open();let mut c=context();c["exe"]=json!("D:\\GameDraw.exe");s.reconcile(c).unwrap();assert_eq!(s.permissions(),(true,false,false));s.reconcile(context()).unwrap();assert_eq!(s.permissions(),(true,false,false));s.close().unwrap();}
#[test] fn failed_backup_does_not_migrate() {let f=fixture();let before=fs::read(f.config()).unwrap();fs::create_dir(f.backup()).unwrap();assert!(Session::open(&f.root,context()).is_err());assert_eq!(fs::read(f.config()).unwrap(),before);assert!(f.marker().exists());}
#[test] fn sibling_marker_survives_profile_rename() {let f=fixture();let s=f.open();fs::rename(&f.root,f.base.join("old")).unwrap();fs::create_dir(&f.root).unwrap();fs::copy(f.base.join("old/config.json"),f.config()).unwrap();assert!(Session::open(&f.root,context()).is_err());drop(s);let n=f.open();assert_eq!(n.permissions(),(false,false,false));n.close().unwrap();}
#[test] fn corrupt_profile_preserved() {let f=Fixture::new(Some(b"{"));assert!(Session::open(&f.root,context()).is_err());assert_eq!(fs::read(f.config()).unwrap(),b"{");assert!(f.marker().exists());}
#[test] fn no_auto_install_even_explicit() {let f=fixture();let mut s=f.open();assert!(s.choose("automatic",None).is_err());assert_eq!(s.permissions(),(false,false,false));assert!(s.close().is_err());}
#[test] #[ignore = "subprocess fixture; invoked by real process test"] fn child_holds_lease() {
    let root=PathBuf::from(std::env::var_os("GD_M01B_CHILD_ROOT").expect("fixture root"));
    let s=Session::open(&root,context()).unwrap();assert_eq!(s.permissions(),(true,true,false));fs::write(root.join("child-ready"),b"ready").unwrap();
    loop {std::thread::sleep(Duration::from_secs(1));std::hint::black_box(&s);}
}
#[test] fn real_process_kill_and_recovery() {
    let f=fixture();let mut child=Command::new(std::env::current_exe().unwrap()).args(["--ignored","--exact","child_holds_lease"]).env("GD_M01B_CHILD_ROOT",&f.root).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let result=(|| {let until=Instant::now()+Duration::from_secs(15);while !f.root.join("child-ready").exists() {if child.try_wait().unwrap().is_some() || Instant::now()>=until {return false;}std::thread::sleep(Duration::from_millis(25));}Session::open(&f.root,context()).is_err()})();
    let _=child.kill();let _=child.wait();assert!(result,"child lease not demonstrated");let s=f.open();assert_eq!(s.permissions(),(false,false,false));s.close().unwrap();
}

#[test] fn shared_config_owner_preserves_other_settings() {let f=fixture();let mut s=f.open();s.patch_other(&json!({"theme":"dark"})).unwrap();s.choose("notify",None).unwrap();assert_eq!(f.value()["theme"],"dark");assert_eq!(s.permissions(),(true,false,false));s.close().unwrap();}
#[test] fn other_settings_cannot_override_consent() {let f=fixture();let mut s=f.open();assert!(s.patch_other(&json!({"updatesAutoDownload":true})).is_err());assert_eq!(s.permissions(),(false,false,false));assert!(s.close().is_err());}

#[test] fn restored_old_config_after_clean_close_revokes() {
    let f=fixture();let mut s=f.open();let old=fs::read(f.config()).unwrap();s.choose("manual",None).unwrap();s.close().unwrap();
    fs::write(f.config(),old).unwrap();let s=f.open();assert_eq!(s.recovery_reason(),store::RecoveryReason::ChangedConfig);assert_eq!(s.permissions(),(false,false,false));assert_eq!(f.value()["unrelated"]["keep"],42);s.close().unwrap();
}
#[test] fn missing_marker_for_migrated_profile_revokes() {
    let f=fixture();f.open().close().unwrap();fs::remove_file(f.marker()).unwrap();let s=f.open();assert_eq!(s.recovery_reason(),store::RecoveryReason::MissingSeal);assert_eq!(s.permissions(),(false,false,false));s.close().unwrap();
}
#[test] fn old_clean_marker_requires_fresh_consent() {
    let f=fixture();f.open().close().unwrap();fs::write(f.marker(),b"gamedraw-update-session-v1:clean\n").unwrap();let s=f.open();assert_eq!(s.recovery_reason(),store::RecoveryReason::LegacySeal);assert_eq!(s.permissions(),(false,false,false));s.close().unwrap();
}
#[test] fn invalid_bound_marker_is_preserved() {
    let f=fixture();let bad=b"gamedraw-update-session-v2:clean:bad\n";fs::write(f.marker(),bad).unwrap();assert!(Session::open(&f.root,context()).is_err());assert_eq!(fs::read(f.marker()).unwrap(),bad);
}
#[test] fn transfer_cannot_publish_after_revoke_and_regrant() {
    let f=fixture();let mut o=Owner::new(f.open(),OperationGate::default());let t=o.begin_download().unwrap();o.choose("manual").unwrap();o.choose("download").unwrap();assert!(o.finish(t,|| -> Result<(),String> {panic!("stale publication")}).is_err());let t=o.begin_download().unwrap();assert_eq!(o.finish(t,||Ok(42)).unwrap(),42);o.quit().unwrap();
}
#[test] fn failed_revocation_invalidates_transfer_before_write() {
    let f=fixture();let mut o=Owner::new(f.open(),OperationGate::default());let t=o.begin_download().unwrap();let mut p=f.value();p["external"]=json!(true);fs::write(f.config(),serde_json::to_vec(&p).unwrap()).unwrap();assert!(o.choose("manual").is_err());assert!(o.checkpoint(&t).is_err());drop(t);assert!(o.quit().is_err());drop(o);let s=f.open();assert_eq!(s.permissions(),(false,false,false));s.close().unwrap();
}
#[test] fn context_change_invalidates_transfer_even_if_context_returns() {
    let f=fixture();let mut o=Owner::new(f.open(),OperationGate::default());let t=o.begin_download().unwrap();let mut c=context();c["exe"]=json!("D:/GameDraw.exe");o.context(c).unwrap();o.context(context()).unwrap();assert!(o.checkpoint(&t).is_err());drop(t);assert!(o.begin_download().is_err());o.quit().unwrap();
}
#[test] fn gate_blocks_restore_quit_and_hide_until_transfer_drains() {
    let f=fixture();let gate=OperationGate::default();let mut o=Owner::new(f.open(),gate.clone());let t=o.begin_download().unwrap();assert!(o.replace_profile(|| -> Result<(),String> {panic!("busy restore")}).is_err());assert!(o.quit().is_err());assert!(o.hide().is_err());o.choose("manual").unwrap();drop(t);o.hide().unwrap();assert!(!gate.status().unwrap().sealed);o.quit().unwrap();assert!(gate.status().unwrap().sealed);
}
#[test] fn controlled_restore_seals_and_denies_old_grant_on_restart() {
    let f=fixture();let gate=OperationGate::default();let mut o=Owner::new(f.open(),gate.clone());let old=fs::read(f.config()).unwrap();o.replace_profile(||fs::write(f.config(),old).map_err(|e|e.to_string())).unwrap();assert!(gate.status().unwrap().sealed);assert!(o.begin_download().is_err());assert!(o.quit().is_err());drop(o);let s=f.open();assert_eq!(s.permissions(),(false,false,false));s.close().unwrap();
}
#[test] fn uncertain_restore_keeps_dirty_and_blocks_writes() {
    let f=fixture();let gate=OperationGate::default();let mut o=Owner::new(f.open(),gate.clone());assert!(o.replace_profile(||Err::<(),_>("partial restore".into())).is_err());assert!(gate.status().unwrap().sealed);assert!(o.patch_other(&json!({"theme":"dark"})).is_err());drop(o);let s=f.open();assert_eq!(s.permissions(),(false,false,false));s.close().unwrap();
}

#[test] fn transfer_from_other_owner_is_rejected() {let a=fixture();let b=fixture();let mut x=Owner::new(a.open(),OperationGate::default());let mut y=Owner::new(b.open(),OperationGate::default());let t=x.begin_download().unwrap();assert!(y.checkpoint(&t).is_err());drop(t);x.quit().unwrap();y.quit().unwrap();}
