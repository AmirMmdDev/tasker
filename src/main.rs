#![windows_subsystem = "windows"]
use std::{fs, path::PathBuf};
use tao::{dpi::LogicalSize, event::{Event, WindowEvent}, event_loop::{ControlFlow, EventLoop}, window::WindowBuilder};
use wry::{WebContext, WebViewBuilder};

fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| ".".into());
    let dir = base.join("Tasker");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = data_dir().join("tasks.json");
    let saved = fs::read_to_string(&file).or_else(|_| fs::read_to_string(data_dir().join("../NYCTasks/tasks.json"))).unwrap_or_default();
    // Passed as a percent-encoded string, so file content can never run as code.
    let encoded: String = saved.bytes().map(|b| format!("%{b:02X}")).collect();

    let events = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Tasker")
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .with_min_inner_size(LogicalSize::new(1050.0, 700.0))
        .build(&events)?;

    let mut ctx = WebContext::new(Some(data_dir().join("webview")));
    let _view = WebViewBuilder::with_web_context(&mut ctx)
        .with_initialization_script(&format!("window.__SAVED__='{encoded}';"))
        .with_html(include_str!("../ui/index.html"))
        .with_ipc_handler(move |req| {
            // Write to a temp file first so a crash cannot corrupt the data.
            let tmp = file.with_extension("tmp");
            if fs::write(&tmp, req.body()).is_ok() {
                let _ = fs::rename(&tmp, &file);
            }
        })
        .build(&window)?;

    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *flow = ControlFlow::Exit;
        }
    });
}
