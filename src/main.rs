#![cfg_attr(target_os="windows", windows_subsystem="windows")]
mod storage;
use fs2::FileExt;
use serde_json::Value;
use std::{fs::{self,OpenOptions},path::PathBuf,cell::RefCell,rc::Rc};
use tao::{dpi::LogicalSize,event::{Event,WindowEvent},event_loop::{ControlFlow,EventLoopBuilder},window::WindowBuilder};
use wry::{WebContext,WebViewBuilder};
enum Msg{Ack(u64,bool,String)}
fn data_dir()->std::io::Result<PathBuf>{let dir=if std::env::args().any(|a|a=="--portable"){std::env::current_exe()?.parent().unwrap_or(std::path::Path::new(".")).join("TaskerData")}else{std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(||PathBuf::from(".")).join("Tasker")};fs::create_dir_all(&dir)?;Ok(dir)}
fn encode(s:&str)->String{s.bytes().map(|b|format!("%{b:02X}")).collect()}
fn main()->Result<(),Box<dyn std::error::Error>>{
    let dir=data_dir()?;
    let lock=OpenOptions::new().create(true).read(true).write(true).open(dir.join("tasker.lock"))?;
    if lock.try_lock_exclusive().is_err(){let _=notify_rust::Notification::new().summary("Tasker").body("Tasker is already running.").show();return Ok(())}
    let store=Rc::new(RefCell::new(storage::Store::open(&dir)?));
    let (saved,load_error)=match store.borrow().load(){Ok(s)=>(s,String::new()),Err(e)=>(String::new(),e.to_string())};
    let events=EventLoopBuilder::<Msg>::with_user_event().build();let proxy=events.create_proxy();
    let window=WindowBuilder::new().with_title(concat!("Tasker ", env!("CARGO_PKG_VERSION"))).with_inner_size(LogicalSize::new(1320.0,850.0)).with_min_inner_size(LogicalSize::new(820.0,560.0)).build(&events)?;
    let mut ctx=WebContext::new(Some(dir.join("webview")));let ipc_store=store.clone();
    let init=format!("window.__SAVED__='{}';window.__LOAD_ERROR__=decodeURIComponent('{}');",encode(&saved),encode(&load_error));
    let view=WebViewBuilder::with_web_context(&mut ctx).with_initialization_script(&init).with_html(include_str!(concat!(env!("OUT_DIR"),"/tasker.html"))).with_navigation_handler(|url|url=="about:blank"||url=="about:srcdoc").with_ipc_handler(move|req|{
        let raw=req.body();if raw.len()>storage::MAX_BYTES+4096{let _=proxy.send_event(Msg::Ack(0,false,"Payload too large".into()));return}
        let msg:Value=match serde_json::from_str(raw){Ok(v)=>v,Err(_)=>return};
        match msg.get("type").and_then(Value::as_str){
            Some("save")=>{let seq=msg.get("seq").and_then(Value::as_u64).unwrap_or(0);let r=msg.get("data").ok_or_else(||"Missing data".to_owned()).and_then(|v|serde_json::to_string(v).map_err(|e|e.to_string())).and_then(|s|ipc_store.borrow().save(&s).map_err(|e|e.to_string()));let (ok,m)=match r{Ok(_)=>(true,String::new()),Err(e)=>(false,e)};let _=proxy.send_event(Msg::Ack(seq,ok,m));}
            Some("backup")=>{let s=ipc_store.borrow().load();match s.and_then(|s|ipc_store.borrow().backup(&s,true)){Ok(_)=>{},Err(e)=>{let _=proxy.send_event(Msg::Ack(0,false,e.to_string()));}}}
            Some("notify")=>{let title:String=msg.get("title").and_then(Value::as_str).unwrap_or("Tasker").chars().take(100).collect();let body:String=msg.get("body").and_then(Value::as_str).unwrap_or("").chars().take(500).collect();std::thread::spawn(move||{let _=notify_rust::Notification::new().summary(&title).body(&body).show();});}
            _=>{}
        }
    }).build(&window)?;
    events.run(move|event,_,flow|{let _keep_alive=(&lock,&store,&ctx);*flow=ControlFlow::Wait;match event{Event::UserEvent(Msg::Ack(seq,ok,msg))=>{let script=format!("window.taskerAck&&window.taskerAck({seq},{ok},decodeURIComponent('{}'));",encode(&msg));let _=view.evaluate_script(&script);},Event::WindowEvent{event:WindowEvent::CloseRequested,..}=>*flow=ControlFlow::Exit,_=>{}}});
}
