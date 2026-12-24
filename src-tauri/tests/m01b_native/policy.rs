//! Isolated native reference for M01B, not compiled into GameDraw.
use serde_json::{json, Value};
const REPO: &str = "FaboulousSan/GameDraw";
fn yes(v: &Value) -> bool { v.as_bool() == Some(true) }
fn exact(v: &Value, keys: &[&str]) -> bool {
    v.as_object().map_or(false, |o| o.len() == keys.len() && keys.iter().all(|k| o.contains_key(*k)))
}
fn check(c: &Value) -> Option<Value> {
    if c["repository"] == REPO && matches!(c["channel"].as_str(), Some("stable" | "beta")) {
        Some(json!({"repository": REPO, "channel": c["channel"]}))
    } else { None }
}
fn transfer(c: &Value) -> Option<Value> {
    let mut b = check(c)?;
    if !matches!(c["edition"].as_str(), Some("portable" | "nsis" | "msi")) { return None; }
    let exe = c["exe"].as_str()?;
    // JS trim's WhiteSpace + LineTerminator set, including BOM but not NEL.
    let trimmed = exe.trim_matches(|c: char| matches!(c, '\u{0009}'..='\u{000D}' | '\u{0020}' | '\u{00A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'));
    if exe.is_empty() || trimmed != exe || exe.contains('\0') { return None; }
    b["edition"] = c["edition"].clone(); b["exe"] = json!(exe); Some(b)
}
fn legacy(p: &Value) -> Value {
    json!({"repository":p.get("updatesGithubRepo").cloned().unwrap_or(json!(REPO)),
        "channel":p.get("updatesChannel").cloned().unwrap_or(json!("stable")),
        "edition":p["updatesEdition"], "exe":p["updatesEditionExe"]})
}
fn make(mode: &str, b: Option<Value>, d: Option<Value>, s: bool) -> Value {
    json!({"revision":1,"mode":mode,"check":b,"download":d,"promptSuppressed":s})
}
fn manual(s: bool) -> Value { make("manual",None,None,s) }
fn valid(p: &Value) -> bool {
    if !exact(p,&["revision","mode","check","download","promptSuppressed"]) || p["revision"].as_f64() != Some(1.0) || !p["promptSuppressed"].is_boolean() { return false; }
    let b=&p["check"]; let d=&p["download"];
    let vb=exact(b,&["repository","channel"]) && check(b).as_ref()==Some(b);
    match p["mode"].as_str() {
        Some("manual") => b.is_null() && d.is_null(),
        Some("notify") => vb && d.is_null(),
        Some("download") => vb && exact(d,&["repository","channel","edition","exe"]) && transfer(d).as_ref()==Some(d) && check(d).as_ref()==Some(b),
        _ => false,
    }
}
pub fn inspect(p: &Value,c: &Value) -> Result<Value,String> {
    if !p.is_object() { return Err("invalid-profile".into()); }
    let b=check(c); let d=transfer(c);
    if let Some(policy)=p.get("updatesPolicy") {
        if !valid(policy) { return Err("invalid-or-future-policy".into()); }
        let s=yes(&policy["promptSuppressed"]);
        if policy["mode"]=="manual" || b.as_ref()!=Some(&policy["check"]) { return Ok(manual(s)); }
        if policy["mode"]=="download" && d.as_ref()==Some(&policy["download"]) { return Ok(make("download",b,d,s)); }
        return Ok(make("notify",b,None,s));
    }
    let s=yes(&p["updatePromptSuppressed"]); let old=legacy(p);
    if !yes(&p["updatesAutoCheck"]) || !yes(&p["updatesConsentAnswered"]) || b.is_none() || check(&old)!=b { return Ok(manual(s)); }
    if yes(&p["updatesAutoDownload"]) && d.is_some() && transfer(&old)==d { return Ok(make("download",b,d,s)); }
    Ok(make("notify",b,None,s))
}
fn snapshot(p: &Value, policy: Value, explicit: bool) -> Value {
    let old=legacy(p); let mut next=p.clone();
    let b=policy["mode"]!="manual" && check(&old).as_ref()==Some(&policy["check"]);
    let d=b && policy["mode"]=="download" && transfer(&old).as_ref()==Some(&policy["download"]);
    next["updatesPolicy"]=policy; next["updatesAutoCheck"]=json!(b); next["updatesAutoDownload"]=json!(d);
    next["updatesConsentAnswered"]=json!(explicit || yes(&p["updatesConsentAnswered"])); next
}
pub fn reconcile(p: &Value,c: &Value,unclean: bool) -> Result<Value,String> {
    let policy=inspect(p,c)?;
    let policy=if unclean { manual(yes(&policy["promptSuppressed"])) } else { policy };
    Ok(snapshot(p,policy,false))
}
pub fn choose(p: &Value,c: &Value,mode: &str,suppress: Option<bool>) -> Result<Value,String> {
    let previous=inspect(p,c)?; let s=suppress.unwrap_or(yes(&previous["promptSuppressed"]));
    let b=check(c); let d=transfer(c);
    let policy=match mode {
        "manual"=>manual(s), "notify" if b.is_some()=>make(mode,b,None,s),
        "download" if d.is_some()=>make(mode,b,d,s), _=>return Err("unavailable mode or context".into()),
    }; Ok(snapshot(p,policy,true))
}
