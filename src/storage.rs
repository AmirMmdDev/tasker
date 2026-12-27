use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;
use std::{fs, path::{Path,PathBuf}, time::{SystemTime,UNIX_EPOCH}, io::Write};
pub const MAX_BYTES:usize=35*1024*1024;
pub type Result<T>=std::result::Result<T,Box<dyn std::error::Error>>;
pub fn validate(raw:&str)->Result<Value>{
    if raw.len()>MAX_BYTES{return Err("Workspace exceeds 35 MB".into())}
    let v:Value=serde_json::from_str(raw)?;
    let o=v.as_object().ok_or("Workspace must be a JSON object")?;
    if o.get("schemaVersion").and_then(Value::as_u64).unwrap_or(1)>2{return Err("Unsupported workspace version".into())}
    if let Some(ps)=o.get("profiles").and_then(Value::as_array){
        if ps.is_empty()||ps.len()>100{return Err("Invalid profile count".into())}
        for p in ps{let p=p.as_object().ok_or("Invalid profile")?;for name in ["tasks","lists","habits","courses","study","projects","trash","archive","sessions","notes","flashcards","grades","classes"]{if let Some(x)=p.get(name){if !x.is_array(){return Err(format!("Invalid {name} collection").into())}}}}
    }else if !o.get("tasks").is_some_and(Value::is_array){return Err("Unrecognized workspace format".into())}
    Ok(v)
}
fn stamp()->u64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()}
pub struct Store{conn:Connection,dir:PathBuf}
impl Store{
    pub fn open(dir:&Path)->Result<Self>{let conn=Connection::open(dir.join("tasker.sqlite3"))?;conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; CREATE TABLE IF NOT EXISTS workspace (id INTEGER PRIMARY KEY CHECK(id=1), payload TEXT NOT NULL, updated INTEGER NOT NULL);")?;Ok(Self{conn,dir:dir.to_owned()})}
    pub fn load(&self)->Result<String>{
        let old:Option<String>=self.conn.query_row("SELECT payload FROM workspace WHERE id=1",[],|r|r.get(0)).optional()?;
        if let Some(s)=old{validate(&s)?;return Ok(s)}
        for path in [self.dir.join("tasks.json"),self.dir.join("../NYCTasks/tasks.json")]{if path.exists(){let s=fs::read_to_string(path)?;validate(&s)?;self.save(&s)?;return Ok(s)}}
        Ok(String::new())
    }
    pub fn save(&self,raw:&str)->Result<()>{validate(raw)?;let prev:Option<String>=self.conn.query_row("SELECT payload FROM workspace WHERE id=1",[],|r|r.get(0)).optional()?;if let Some(s)=prev{if validate(&s).is_ok(){self.backup(&s,false)?}else{self.quarantine(&s)?}}self.conn.execute("INSERT INTO workspace(id,payload,updated) VALUES(1,?1,?2) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload,updated=excluded.updated",params![raw,stamp() as i64])?;self.backup(raw,false)?;Ok(())}
    fn quarantine(&self,raw:&str)->Result<()>{let f=self.dir.join(format!("corrupt-workspace-{}.json",stamp()));fs::write(f,raw)?;Ok(())}
    pub fn backup(&self,raw:&str,manual:bool)->Result<()>{if raw.is_empty(){return Ok(())}validate(raw)?;let folder=self.dir.join("backups");fs::create_dir_all(&folder)?;let now=stamp();let name=if manual{format!("manual-{now}.json")}else{format!("daily-{}.json",now/86400)};let dest=folder.join(name);if dest.exists(){return Ok(())}let tmp=folder.join(format!(".backup-{}-{now}.tmp",std::process::id()));{let mut f=fs::File::create(&tmp)?;f.write_all(raw.as_bytes())?;f.sync_all()?;}fs::rename(tmp,dest)?;let mut daily:Vec<_>=fs::read_dir(&folder)?.filter_map(|x|x.ok()).filter(|x|x.file_name().to_string_lossy().starts_with("daily-")&&x.path().extension().and_then(|s|s.to_str())==Some("json")).collect();daily.sort_by_key(|x|x.file_name());let extra=daily.len().saturating_sub(30);for f in daily.into_iter().take(extra){let _=fs::remove_file(f.path());}Ok(())}
}
#[cfg(test)]mod tests{use super::*;#[test]fn validates_legacy_and_v2(){assert!(validate(r#"{"tasks":[]}"#).is_ok());assert!(validate(r#"{"schemaVersion":2,"profiles":[{"tasks":[]}]}"#).is_ok());assert!(validate(r#"{"profiles":[{"tasks":"oops"}]}"#).is_err());assert!(validate(r#"{"schemaVersion":3,"profiles":[{}]}"#).is_err());}}
