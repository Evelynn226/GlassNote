#![windows_subsystem = "windows"]
mod document;
mod formats;
mod placement;
mod system;
mod update;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
    platform::windows::{IconExtWindows, WindowBuilderExtWindows, WindowExtWindows},
    window::{Icon, ResizeDirection, Window, WindowBuilder, WindowId},
};
use wry::{DragDropEvent, WebContext, WebViewBuilder, WebViewBuilderExtWindows};

enum Msg {
    Call(WindowId, Value),
    Send(WindowId, Value),
    External(Value),
    Timeout(WindowId, u64),
}
fn string<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}
fn reply(id: &Value, r: Result<Value>) -> Value {
    match r {
        Ok(data) => json!({"id":id,"data":data}),
        Err(e) => json!({"id":id,"error":format!("{e:#}")}),
    }
}

fn work(path: &Path, v: &Value) -> Result<Value> {
    match string(v, "op") {
        "read" => {
            let p = Path::new(string(v, "path"));
            let enc = if v["stamp"].is_string() && v["stamp"] != document::stamp(p) {
                ""
            } else {
                string(v, "enc")
            };
            document::read(p, enc).with_context(|| p.display().to_string())
        }
        "save" => document::save(v),
        "persist" => {
            document::atomic_write(path, &serde_json::to_vec_pretty(&v["value"])?)?;
            Ok(Value::Null)
        }
        "fonts" => Ok(json!(system::fonts())),
        "paste" => Ok(json!(system::clipboard_text()?)),
        "menu" => Ok(json!(system::menu(v["on"].as_bool())?)),
        "defaults" => formats::defaults(),
        "formats" => Ok(json!(formats::register(v["on"].as_bool())?)),
        _ => anyhow::bail!("未知操作"),
    }
}
fn main() {
    if let Err(e) = run() {
        rfd::MessageDialog::new()
            .set_title("GlassNote")
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!("{e:#}"))
            .show();
    }
}

// Keep pending transfer data in memory until the destination confirms that
// CodeMirror has reconstructed the editor (including its clean baseline).
struct Transfer {
    origin: WindowId,
    request: Value,
    data: Value,
    token: u64,
}
struct Frame {
    web: wry::WebView,
    win: Window,
    geometry: Value,
    initial: Value,
    session: Value,
    files: Vec<(String, String)>,
    transfer: Option<Transfer>,
    ready: bool,
    revealed: bool,
}
impl Frame {
    fn send(&self, v: &Value) {
        let _ = self.web.evaluate_script(&format!("window.receive?.({v})"));
    }
    fn show(&self) {
        if self.win.is_minimized() {
            self.win.set_minimized(false)
        }
        self.win.set_focus()
    }
}
impl Drop for Frame {
    fn drop(&mut self) {
        system::cloak(self.win.hwnd(), true);
        self.win.set_visible(false);
        rf_glass::set_opening(self.win.hwnd(), false);
        rf_glass::detach(self.win.hwnd());
    }
}

fn create_frame(
    events: &EventLoopWindowTarget<Msg>,
    proxy: &EventLoopProxy<Msg>,
    context: &mut WebContext,
    mut geometry: Value,
    initial: Value,
    transfer: Option<Transfer>,
) -> Result<Frame> {
    let builder = WindowBuilder::new()
        .with_title("GlassNote")
        .with_visible(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_no_redirection_bitmap(true)
        .with_drag_and_drop(false)
        .with_window_icon(Icon::from_resource(1, None).ok());

    let display = events
        .available_monitors()
        .find(|m| m.name().as_deref() == geometry["monitor"].as_str())
        .or_else(|| events.primary_monitor());
    let win = placement::restore(builder, display, &geometry).build(events)?;
    let maximized = geometry["maximized"] == true;
    placement::capture(&win, &mut geometry);
    geometry["maximized"] = json!(maximized);
    let hwnd = win.hwnd();
    let cloaked = system::cloak(hwnd, true);
    let id = win.id();
    let ipc = proxy.clone();
    let dropper = proxy.clone();

    let html = include_str!("../ui/index.html")
        .replace("/*style*/", include_str!("../ui/style.css"))
        .replace("<!--scenery-->", include_str!("../assets/lake.svg"))
        .replace("<!--logo-->", include_str!("../assets/note.svg"));
    let first = std::cell::Cell::new(true);
    // Let DWM and the glass engine prepare the window while WebView2 loads.
    // Never wait for a frame on a hidden HWND if cloaking is unavailable.
    if cloaked {
        rf_glass::set_opening(hwnd, true);
        win.set_visible(true);
        if maximized {
            win.set_maximized(true);
        }
        let mut look = initial["store"]["settings"].clone();
        if !look.is_object() {
            look = json!({});
        }
        look["dark"] = json!(look["theme"] == "dark");
        system::look(hwnd, &look);
    }
    let web = WebViewBuilder::new_with_web_context(context)
        .with_transparent(true)
        .with_html(html)
        .with_navigation_handler(move |url| {
            url == "about:blank" || (url.starts_with("data:text/html") && first.replace(false))
        })
        .with_browser_accelerator_keys(false)
        .with_default_context_menus(false)
        .with_hotkeys_zoom(false)
        .with_general_autofill_enabled(false)
        .with_drag_drop_handler(move |e| {
            let v = match e {
                DragDropEvent::Drop { paths, .. } => json!({"event":"open","paths":paths}),
                DragDropEvent::Enter { .. } => json!({"event":"drop","on":true}),
                DragDropEvent::Leave => json!({"event":"drop","on":false}),
                _ => return true,
            };
            let _ = dropper.send_event(Msg::Send(id, v));
            true
        })
        .with_ipc_handler(move |req| {
            if let Ok(v) = serde_json::from_str(req.body()) {
                let _ = ipc.send_event(Msg::Call(id, v));
            }
        })
        .build(&win)
        .inspect_err(|_| {
            rf_glass::set_opening(hwnd, false);
            rf_glass::detach(hwnd);
        })?;

    Ok(Frame {
        web,
        win,
        geometry,
        initial,
        transfer,
        session: Value::Null,
        files: vec![],
        ready: false,
        revealed: false,
    })
}

type Frames = HashMap<WindowId, Frame>;
fn update_watch(frames: &Frames, tx: &mpsc::Sender<Vec<(String, String)>>) {
    let mut paths = HashMap::new();
    for (path, stamp) in frames.values().flat_map(|w| &w.files) {
        paths.insert(path.clone(), stamp.clone());
    }
    let _ = tx.send(paths.into_iter().collect());
}

fn cancel_transfer(frames: &mut Frames, id: WindowId) {
    if let Some(frame) = frames.remove(&id)
        && let Some(t) = &frame.transfer
        && let Some(origin) = frames.get(&t.origin)
    {
        origin.send(&json!({"id":t.request,"error":"新窗口未能接收文档，标签已保留。"}));
    }
}
fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() == 1 && args[0] == "--uninstall-integration" {
        if system::menu(None)? {
            system::menu(Some(false))?;
        }
        if formats::register(None)? {
            formats::register(Some(false))?;
        }
        return Ok(());
    }
    if args.len() == 1 && (args[0] == "--register" || args[0] == "--unregister") {
        system::menu(Some(args[0] == "--register"))?;
        return Ok(());
    }
    let paths: Vec<PathBuf> = args
        .iter()
        .map(std::path::absolute)
        .collect::<std::io::Result<_>>()?;
    let dir = system::data_dir()?;
    let Some(lock) = system::instance(&dir, &paths)? else {
        return Ok(());
    };
    let file = dir.join("session.json");
    let prefs = fs::read(&file)
        .ok()
        .and_then(|data| serde_json::from_slice::<Value>(&data).ok())
        .unwrap_or_default();
    let events = EventLoopBuilder::<Msg>::with_user_event().build();

    let proxy = events.create_proxy();
    let mut context = WebContext::new(Some(dir.join("WebView2")));
    let first = create_frame(
        &events,
        &proxy,
        &mut context,
        prefs["window"].clone(),
        json!({"store":prefs,"paths":paths}),
        None,
    )?;
    let mut focused = first.win.id();
    let mut frames = HashMap::from([(focused, first)]);
    let mut next_token = 0_u64;
    let (tasks, rx) = mpsc::channel::<(WindowId, Value)>();
    let tx = proxy.clone();
    thread::spawn(move || {
        for (id, v) in rx {
            let result = work(&file, &v);
            if tx
                .send_event(Msg::Send(id, reply(&v["id"], result)))
                .is_err()
            {
                break;
            }
        }
    });
    let (watch, receiver) = mpsc::channel();
    let mut monitor = Some((dir, receiver, proxy.clone()));
    type Target = EventLoopWindowTarget<Msg>;
    let handler = move |e: Event<Msg>, target: &Target, flow: &mut ControlFlow| {
        let _guard = &lock;
        *flow = ControlFlow::Wait;
        let (id, mut v) = match e {
            Event::WindowEvent {
                window_id: id,
                event,
                ..
            } => {
                let Some(frame) = frames.get_mut(&id) else {
                    return;
                };
                match event {
                    WindowEvent::CloseRequested => {
                        if frame.transfer.is_some() {
                            cancel_transfer(&mut frames, id);
                        } else if frame.ready {
                            frame.send(&json!({"event":"close"}))
                        } else {
                            frames.remove(&id);
                        }
                        if frames.is_empty() {
                            *flow = ControlFlow::Exit
                        }
                    }
                    WindowEvent::Focused(true) => focused = id,
                    WindowEvent::Resized(_) => {
                        placement::capture(&frame.win, &mut frame.geometry);
                        frame.send(&json!({"event":"size","max":frame.win.is_maximized()}));
                    }
                    _ => {}
                }
                return;
            }
            Event::UserEvent(Msg::Timeout(id, token)) => {
                if frames
                    .get(&id)
                    .and_then(|f| f.transfer.as_ref())
                    .is_some_and(|t| t.token == token)
                {
                    cancel_transfer(&mut frames, id);
                }
                return;
            }
            Event::UserEvent(Msg::Call(id, v)) => (id, v),
            Event::UserEvent(Msg::Send(id, v)) => {
                if let Some(frame) = frames.get(&id) {
                    frame.send(&v)
                }
                return;
            }
            Event::UserEvent(Msg::External(v)) => {
                if v["event"] == "open" {
                    let default = frames
                        .get(&focused)
                        .filter(|w| w.transfer.is_none())
                        .or_else(|| frames.values().find(|w| w.transfer.is_none()));
                    if let Some(paths) = v["paths"].as_array() {
                        if paths.is_empty()
                            && let Some(f) = default
                        {
                            f.show();
                        }
                        for path in paths {
                            let existing = frames.values().find(|w| {
                                w.files.iter().any(|(p, _)| {
                                    p.eq_ignore_ascii_case(path.as_str().unwrap_or(""))
                                })
                            });
                            if let Some(f) = existing.or(default) {
                                f.show();
                                f.send(&json!({"event":"open","paths":[path]}));
                            }
                        }
                    }
                } else {
                    for w in frames
                        .values()
                        .filter(|w| w.files.iter().any(|(p, _)| v["path"] == *p))
                    {
                        w.send(&v)
                    }
                }
                return;
            }
            _ => return,
        };
        // Direct file opens and Save As must also respect tabs already
        // owned by another window, including ones with unsaved edits.
        if matches!(string(&v, "op"), "read" | "save")
            && let Some(sender) = frames.get(&id)
        {
            let path = string(&v, "path");
            let owns = sender
                .files
                .iter()
                .any(|(p, _)| p.eq_ignore_ascii_case(path));
            if !owns
                && let Some(other) = frames.iter().find_map(|(&k, f)| {
                    (k != id && f.files.iter().any(|(p, _)| p.eq_ignore_ascii_case(path)))
                        .then_some(f)
                })
            {
                if v["op"] == "save" {
                    sender.send(
                        &json!({"id":v["id"],"error":"目标文档已在其他窗口打开，请先关闭该标签。"}),
                    );
                } else {
                    other.show();
                    other.send(&json!({"event":"select","path":path}));
                    sender.send(&json!({"id":v["id"],"data":{"redirected":true}}));
                }
                return;
            }
        }
        let Some(frame) = frames.get_mut(&id) else {
            return;
        };
        let win = &frame.win;
        let hwnd = win.hwnd();
        let data = match string(&v, "op") {
            "boot" => {
                if !frame.ready {
                    let _ = frame.web.evaluate_script(include_str!("../ui/bundle.js"));
                }
                return;
            }
            "init" => {
                frame.ready = true;
                if let Some((dir, rx, tx)) = monitor.take() {
                    thread::spawn(move || {
                        system::monitor(dir, rx, |v| tx.send_event(Msg::External(v)).is_ok())
                    });
                }
                let mut init = frame.initial.take();
                if !init.is_object() {
                    return;
                }
                init["max"] = json!(win.is_maximized() || frame.geometry["maximized"] == true);
                init["version"] = json!(update::VERSION);
                init["formats"] = json!(formats::register(None).unwrap_or(false));
                init["count"] = json!(formats::count());
                init["encodings"] = json!(document::ENCODINGS);
                init["menu"] = json!(system::menu(None).unwrap_or(false));
                if let Some(t) = frame.transfer.as_mut() {
                    init["transfer"] = t.data.take();
                }
                init
            }
            "detach" => {
                next_token += 1;
                let token = next_token;
                let transfer = Transfer {
                    origin: id,
                    request: v["id"].take(),
                    data: v["doc"].take(),
                    token,
                };
                let mut geo = frame.geometry.clone();
                geo["maximized"] = json!(false);
                for key in ["left", "top"] {
                    geo[key] = json!(geo[key].as_f64().unwrap_or_default() + 34.);
                }
                if v["atCursor"] == true
                    && let Ok(pos) = target.cursor_position()
                    && let Some(m) = target.monitor_from_point(pos.x, pos.y)
                {
                    let origin = m.position();
                    geo["monitor"] = json!(m.name());
                    geo["left"] = json!((pos.x - origin.x as f64) / m.scale_factor() - 100.);
                    geo["top"] = json!((pos.y - origin.y as f64) / m.scale_factor() - 48.);
                }
                let init = json!({"store":v["store"],"paths":[]});
                let request = transfer.request.clone();
                match create_frame(target, &proxy, &mut context, geo, init, Some(transfer)) {
                    Ok(new) => {
                        let dest = new.win.id();
                        frames.insert(dest, new);
                        let timeout = proxy.clone();
                        thread::spawn(move || {
                            thread::sleep(std::time::Duration::from_secs(20));
                            let _ = timeout.send_event(Msg::Timeout(dest, token));
                        });
                    }
                    Err(e) => frame.send(&reply(&request, Err(e))),
                }
                return;
            }
            "received" => {
                if let Some(t) = frame.transfer.take()
                    && let Some(origin) = frames.get(&t.origin)
                {
                    origin.send(&reply(&t.request, Ok(json!(true))))
                }
                return;
            }
            "reject" => {
                if frame.transfer.is_some() {
                    cancel_transfer(&mut frames, id);
                }
                return;
            }
            "watch" => {
                if let Ok(list) = serde_json::from_value(v["list"].take()) {
                    frame.files = list;
                }
                update_watch(&frames, &watch);
                return;
            }
            "shared" => {
                v["event"] = json!("shared");
                for (&other, w) in &frames {
                    if other != id && w.ready {
                        w.send(&v)
                    }
                }
                return;
            }
            "persist" => {
                placement::capture(win, &mut frame.geometry);
                v["value"]["window"] = frame.geometry.clone();
                frame.session = v["value"].clone();
                // During a running session keep all file-backed tabs in the
                // snapshot. On final exit only the last open window remains.
                if v["value"]["settings"]["restore"] == true
                    && let Some(tabs) = v["value"]["tabs"].as_array_mut()
                {
                    for (&other, w) in &frames {
                        if other != id
                            && let Some(list) = w.session["tabs"].as_array()
                        {
                            tabs.extend_from_slice(list);
                        }
                    }
                }
                let _ = tasks.send((id, v));
                return;
            }
            "look" => {
                system::look(hwnd, &v);
                return;
            }
            "reveal" => {
                if !frame.revealed {
                    frame.revealed = true;
                    if !win.is_visible() {
                        win.set_visible(true);
                        if frame.geometry["maximized"] == true {
                            win.set_maximized(true);
                        }
                    }
                    system::cloak(hwnd, false);
                    rf_glass::set_opening(hwnd, false);
                    rf_glass::shown(hwnd);
                    win.set_focus();
                }
                return;
            }
            "lens" => {
                system::lens(hwnd, &v);
                return;
            }
            "updates" => {
                let tx = proxy.clone();
                thread::spawn(move || {
                    let _ = tx.send_event(Msg::Send(id, reply(&v["id"], update::check())));
                });
                return;
            }
            "homepage" => {
                frame.send(&reply(&v["id"], update::open(v["releases"] == true)));
                return;
            }
            "status" => system::status(hwnd),
            "title" => {
                win.set_title(string(&v, "value"));
                return;
            }
            "openDialog" => json!(
                rfd::FileDialog::new()
                    .set_parent(win)
                    .pick_files()
                    .unwrap_or_default()
            ),
            "saveDialog" => json!(
                rfd::FileDialog::new()
                    .set_parent(win)
                    .set_file_name(string(&v, "name"))
                    .save_file()
            ),
            "min" => {
                win.set_minimized(true);
                return;
            }
            "max" => {
                win.set_maximized(!win.is_maximized());
                return;
            }
            "drag" => {
                let _ = win.drag_window();
                return;
            }
            "resize" => {
                use ResizeDirection::*;
                let dir = match string(&v, "dir") {
                    "n" => North,
                    "s" => South,
                    "e" => East,
                    "w" => West,
                    "ne" => NorthEast,
                    "nw" => NorthWest,
                    "sw" => SouthWest,
                    _ => SouthEast,
                };
                let _ = win.drag_resize_window(dir);
                return;
            }

            "quit" => {
                frames.remove(&id);
                update_watch(&frames, &watch);
                if frames.is_empty() {
                    *flow = ControlFlow::Exit
                } else if let Some((&next, w)) =
                    frames.iter().find(|(_, w)| w.ready && w.transfer.is_none())
                {
                    if focused == id {
                        focused = next
                    }
                    w.send(&json!({"event":"snapshot"}));
                }
                return;
            }
            _ => {
                let _ = tasks.send((id, v));
                return;
            }
        };
        frame.send(&reply(&v["id"], Ok(data)));
    };
    events.run(handler)
}
