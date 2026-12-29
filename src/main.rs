#![windows_subsystem = "windows"]
mod actions;
mod document;
mod formats;
mod gutter;
mod links;
mod model;
mod placement;
mod syntax;
mod system;
mod update;
mod view;
use anyhow::{Context as _, Result};
use gpui::{
    App, Bounds, Context as Cx, Div, Entity, FocusHandle, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, Subscription,
    Window, WindowBackgroundAppearance, WindowOptions, div, point, prelude::*, px, relative, rgb,
    rgba, size,
};
use gpui_component::{
    Root, Theme, ThemeMode,
    input::{Editor, EditorState, Input, InputEvent, InputState, Rope, RopeExt, TabSize},
};
use model::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
type Sender = async_channel::Sender<Msg>;
type Shared = Rc<RefCell<Hub>>;
type Pt = Point<Pixels>;
enum Msg {
    Wake(String),
    Changed(String, String),
    Config,
    Tick,
    Quit,
    Version(Result<Value>, bool),
    Preview(String, Option<links::Meta>),
    Loaded(Value, Result<Value>),
    RestoreDone(Value),
    Error(String),
    Dialog(Option<Op>),
}
struct Slot {
    tx: Sender,
    snapshot: Value,
    paths: Vec<(String, String)>,
}
struct Hub {
    prefs: Value,
    recent: Vec<String>,
    windows: HashMap<isize, Slot>,
    focused: isize,
    watch: mpsc::Sender<Vec<(String, String)>>,
    file: PathBuf,
    next: usize,
}
impl Hub {
    fn owner(&self, path: &str) -> Option<isize> {
        self.windows
            .iter()
            .find(|(_, s)| s.paths.iter().any(|(p, _)| same(path, p)))
            .map(|(id, _)| *id)
    }
    fn route(&self, msg: Value) {
        if msg["event"] == "open" {
            let mut names = msg["paths"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .peekable();
            if names.peek().is_none()
                && let Some(slot) = self.windows.get(&self.focused)
            {
                let _ = slot.tx.try_send(Msg::Wake(String::new()));
            }
            for path in names {
                if let Some(slot) = self.windows.get(&self.owner(path).unwrap_or(self.focused)) {
                    let _ = slot.tx.try_send(Msg::Wake(path.into()));
                }
            }
        } else if let Some(id) = self.owner(get(&msg, "path")) {
            let _ = self.windows[&id].tx.try_send(Msg::Changed(
                get(&msg, "path").into(),
                get(&msg, "stamp").into(),
            ));
        }
    }
    fn persist(&self, id: isize) -> Result<()> {
        let mut val = self.windows[&id].snapshot.clone();
        if !val.is_object() {
            return Ok(());
        }
        val["settings"] = self.prefs.clone();
        val["recent"] = json!(self.recent);
        if self.prefs["restore"] == true {
            for (&other, slot) in &self.windows {
                if other != id
                    && let Some(t) = slot.snapshot["tabs"].as_array()
                {
                    val["tabs"].as_array_mut().unwrap().extend_from_slice(t)
                }
            }
        } else {
            val["tabs"] = json!([]);
            val["active"] = Value::Null;
            val["panes"] = Value::Null;
        }
        document::atomic_write(&self.file, &serde_json::to_vec_pretty(&val)?)
    }
    fn watch(&self) {
        let _ = self.watch.send(
            self.windows
                .values()
                .flat_map(|s| s.paths.iter().cloned())
                .collect(),
        );
    }
}
#[derive(Default)]
struct Ui {
    home: bool,
    menu: String,
    menu_buttons: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    menu_rect: std::cell::Cell<Option<Bounds<Pixels>>>,
    leave_menu: Option<Instant>,
    anchor: [f32; 2],
    panel: String,
    section: usize,
    drag: Option<(usize, Pt)>,
    target: Option<usize>,
    tear: bool,
    resizing: bool,
    slider: Option<(String, f32, f32, f32, f32, f32)>,
    tab_start: usize,
    tip: Option<(String, Instant)>,
    fonts: Vec<String>,
    update: String,
    available: bool,
    preview_shown: bool,
    preview: Option<(links::Link, Pt, Instant)>,
    press: Option<(links::Link, Pt)>,
    cache: HashMap<String, Option<links::Meta>>,
    fetching: Option<String>,
    search: String,
    regex: bool,
    case: bool,
    word: bool,
    live: bool,
    shown: bool,
    painted: Option<bool>,
    title: String,
}
struct Note {
    hwnd: isize,
    hub: Shared,
    tx: Sender,
    focus: FocusHandle,
    settings: Value,
    dark: bool,
    ui: Ui,
    geo: Value,
    born: Instant,
    docs: Vec<Doc>,
    active: usize,
    pair: Option<[usize; 2]>,
    side: usize,
    ratio: f32,
    mirror: Option<Entity<EditorState>>,
    subs: HashMap<usize, Vec<Subscription>>,
    query: Entity<InputState>,
    replacement: Entity<InputState>,
    pending: Vec<String>,
    restoring: bool,
    dirty: bool,
    closed: bool,
    modal: bool,
    ops: std::collections::VecDeque<Op>,
}
fn get<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn num(v: &Value, k: &str) -> f32 {
    v[k].as_f64().unwrap_or_default() as f32
}
fn dark(v: &Value) -> bool {
    match get(v, "theme") {
        "dark" => true,
        "light" => false,
        _ => {
            winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
                .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
                .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme"))
                .unwrap_or(1)
                == 0
        }
    }
}
fn defaults() -> Value {
    json!({"theme":"system","glass":true,"flatMaximized":true,"frost":60,"refraction":40,"saturation":50,"tint":35,"wash":30,"hue":185,
        "uiFont":"Microsoft YaHei UI","codeFont":"Consolas","uiSize":12,"codeSize":13,"lineHeight":1.6,"spacing":0,
        "autoUpdate":true,"typographyVersion":1,"tabSize":4,"restore":true,"remember":true,"wrap":false,
        "wrapMarks":true,"folds":true,"lines":true,"onlinePreview":true})
}
fn set_theme(dark: bool, settings: &Value, cx: &mut App) {
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        None,
        cx,
    );
    Theme::global_mut(cx).tokens.background = gpui::transparent_black().into();
    let theme = Theme::global_mut(cx);
    theme.font_family = get(settings, "uiFont").to_owned().into();
    let style = &mut std::sync::Arc::make_mut(&mut theme.highlight_theme).style;
    style.editor_gutter_background = Some(rgba(if dark { 0x1213181c } else { 0x8388920b }).into());
    style.editor_active_line = Some(rgba(if dark { 0xffffff0d } else { 0x4059670c }).into());
    Theme::sync_base(cx);
}
fn alert(s: impl ToString) {
    rfd::MessageDialog::new()
        .set_title("GlassNote")
        .set_description(s.to_string())
        .set_level(rfd::MessageLevel::Error)
        .show();
}
fn main() {
    if let Err(e) = run() {
        alert(format!("{e:#}"))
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

    let store: Value = if file.exists() {
        serde_json::from_slice(&fs::read(&file)?).context("无法读取会话文件，原文件已保留")?
    } else {
        json!({})
    };
    let mut prefs = defaults();
    if let Some(old) = store["settings"].as_object() {
        prefs.as_object_mut().unwrap().extend(old.clone());
    }
    let recent = if prefs["remember"] == true {
        serde_json::from_value(store["recent"].clone()).unwrap_or_default()
    } else {
        Vec::new()
    };
    let log = dir.join("last-error.txt");
    std::panic::set_hook(Box::new(move |p| {
        let _ = fs::write(
            &log,
            format!("{p}\n{}", std::backtrace::Backtrace::force_capture()),
        );
    }));
    gpui::Application::with_platform(Rc::new(gpui_platform_windows::WindowsPlatform::new(false)?))
        .with_assets(view::Assets)
        .run(move |cx| {
            gpui_component::init(cx);
            syntax::register();
            gpui_component::set_locale("zh-CN");
            set_theme(dark(&prefs), &prefs, cx);
            let (watch, rx) = mpsc::channel();
            let (tx, events) = async_channel::unbounded();
            let hub = Rc::new(RefCell::new(Hub {
                prefs,
                recent,
                windows: HashMap::new(),
                focused: 0,
                watch,
                file,
                next: 0,
            }));
            let mut init = store;
            init["paths"] = json!(paths);
            if let Err(e) = frame(hub.clone(), init, None, cx) {
                alert(format!("{e:#}"));
                cx.quit();
                return;
            }
            thread::spawn(move || system::monitor(dir, rx, |v| tx.try_send(v).is_ok()));
            cx.spawn(async move |_| {
                let _lock = lock;
                while let Ok(msg) = events.recv().await {
                    hub.borrow().route(msg);
                }
            })
            .detach();
            cx.activate(true)
        });
    Ok(())
}
fn frame(hub: Shared, store: Value, transfer: Option<Doc>, cx: &mut App) -> Result<()> {
    let geo = store["window"].clone();
    let opts = WindowOptions {
        window_bounds: Some(placement::restore(&geo, cx)),
        window_min_size: Some(size(px(680.), px(450.))),
        titlebar: None,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    };
    cx.open_window_sync(opts, move |w, cx| {
        let RawWindowHandle::Win32(h) = HasWindowHandle::window_handle(&*w).unwrap().as_raw()
        else {
            unreachable!()
        };
        let hwnd = h.hwnd.get();
        system::cloak(hwnd, true);
        w.set_window_title("GlassNote");
        unsafe {
            let module =
                windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null());
            let icon = LoadIconW(module, std::ptr::without_provenance::<u16>(1));
            if !icon.is_null() {
                for i in [ICON_BIG, ICON_SMALL] {
                    SendMessageW(hwnd as _, WM_SETICON, i as _, icon as _);
                }
            }
        }
        let settings = hub.borrow().prefs.clone();
        let dark = dark(&settings);
        rf_glass::set_opening(hwnd, true);
        let mut params = settings.clone();
        params["dark"] = json!(dark);
        system::look(hwnd, &params);
        let (tx, rx) = async_channel::unbounded();
        hub.borrow_mut().windows.insert(
            hwnd,
            Slot {
                tx: tx.clone(),
                paths: vec![],
                snapshot: store.clone(),
            },
        );
        hub.borrow_mut().focused = hwnd;
        let view = cx.new(|cx: &mut Cx<Note>| {
            let focus = cx.focus_handle();
            w.focus(&focus, cx);
            let closer = tx.clone();
            w.on_window_should_close(cx, move |_, _| {
                let _ = closer.try_send(Msg::Quit);
                false
            });
            cx.observe_window_activation(w, |a, w, cx| {
                if w.is_window_active() {
                    a.hub.borrow_mut().focused = a.hwnd
                } else {
                    a.ui.menu.clear();
                    a.ui.preview = None;
                    a.ui.press = None;
                    a.cancel_drag();
                    cx.notify()
                }
            })
            .detach();
            cx.observe_window_bounds(w, |a, w, cx| {
                placement::capture(w, a.hwnd, &mut a.geo, cx);
                a.dirty = true;
                a.ui.preview = None;
                cx.notify()
            })
            .detach();
            let timer = tx.clone();
            // DWM can pause frame callbacks while cloaked. Wake the first frame
            // explicitly and keep the opaque fallback if capture is still starting.
            cx.spawn_in(w, async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(12))
                        .await;
                    let done = this.update_in(cx, |a, w, cx| {
                        if a.closed || a.ui.shown {
                            return true;
                        }
                        let state = rf_glass::state(a.hwnd);
                        let ms = a.born.elapsed().as_millis();
                        if (ms < 100 && (a.restoring || !a.pending.is_empty()))
                            || (ms < 165 && state == rf_glass::GlassState::Starting)
                        {
                            return false;
                        }
                        let live = state == rf_glass::GlassState::Running;
                        if ms < 250 && a.ui.painted != Some(live) {
                            a.ui.live = live;
                            cx.notify();
                            w.refresh();
                            unsafe {
                                windows_sys::Win32::Graphics::Gdi::InvalidateRect(
                                    a.hwnd as _,
                                    std::ptr::null(),
                                    0,
                                );
                            }
                            return false;
                        }
                        a.ui.shown = true;
                        system::cloak(a.hwnd, false);
                        rf_glass::set_opening(a.hwnd, false);
                        rf_glass::shown(a.hwnd);
                        cx.notify();
                        true
                    });
                    if !matches!(done, Ok(false)) {
                        break;
                    }
                }
            })
            .detach();
            cx.spawn_in(w, async move |this, cx| {
                while let Ok(msg) = rx.recv().await {
                    // A native dialog or shell callback can run a nested message
                    // pump while GPUI still owns the window. Retain the message
                    // across that temporary borrow and retry in order.
                    let mut pending = Some(msg);
                    while pending.is_some() {
                        if this.upgrade().is_none() {
                            return;
                        }
                        let _ = cx.update(|w, app| {
                            this.update(app, |a, cx| a.receive(pending.take().unwrap(), w, cx))
                        });
                        if pending.is_some() {
                            cx.background_executor()
                                .timer(Duration::from_millis(25))
                                .await;
                        }
                    }
                }
            })
            .detach();
            thread::spawn(move || {
                loop {
                    thread::sleep(Duration::from_millis(85));
                    if timer.is_empty() && timer.try_send(Msg::Tick).is_err() {
                        break;
                    }
                    if timer.is_closed() {
                        break;
                    }
                }
            });
            let query = cx.new(|cx| InputState::new(w, cx));
            let replacement = cx.new(|cx| InputState::new(w, cx));
            let mut a = Note {
                hwnd,
                hub,
                tx,
                focus,
                settings,
                dark,
                geo,
                born: Instant::now(),
                ui: Ui::default(),
                docs: vec![],
                active: 0,
                pair: None,
                side: 0,
                ratio: num(&store, "ratio"),
                mirror: None,
                subs: HashMap::new(),
                query,
                replacement,
                pending: vec![],
                restoring: false,
                dirty: true,
                closed: false,
                modal: false,
                ops: Default::default(),
            };
            if !(0.23..=0.77).contains(&a.ratio) {
                a.ratio = 0.5
            }
            if let Some(doc) = transfer {
                a.add(doc, w, cx);
            } else {
                if a.settings["autoUpdate"] == true {
                    a.check(true)
                }
                a.boot(store);
            }
            a
        });
        cx.new(|cx| Root::new(view, w, cx))
    })?;
    Ok(())
}
impl Note {
    fn toast(&mut self, s: impl Into<String>) {
        self.ui.tip = Some((s.into(), Instant::now()))
    }
    fn browse(&self, url: String) {
        let tx = self.tx.clone();
        thread::spawn(move || {
            if let Err(e) = update::browse(&url) {
                let _ = tx.try_send(Msg::Error(e.to_string()));
            }
        });
    }
    fn check(&mut self, auto: bool) {
        let tx = self.tx.clone();
        self.ui.update = "正在检查更新…".into();
        thread::spawn(move || {
            let _ = tx.try_send(Msg::Version(update::check(), auto));
        });
    }
    fn receive(&mut self, msg: Msg, w: &mut Window, cx: &mut Cx<Self>) {
        if self.closed {
            return;
        }
        match msg {
            Msg::Quit => self.action("quit", w, cx),
            Msg::Dialog(result) => self.resume(result, w, cx),
            Msg::Error(e) => self.toast(e),
            Msg::Config => {
                let prefs = self.hub.borrow().prefs.clone();
                if self.settings != prefs {
                    self.settings = prefs;
                    self.apply(w, cx)
                }
            }
            Msg::Wake(path) => {
                if unsafe { IsIconic(self.hwnd as _) } != 0 {
                    unsafe {
                        ShowWindow(self.hwnd as _, SW_RESTORE);
                    }
                }
                w.activate_window();
                if !path.is_empty() {
                    self.open(vec![path], "", w, cx)
                }
            }
            Msg::Changed(path, stamp) => {
                if let Some(d) = self.docs.iter_mut().find(|d| same(&d.path, &path)) {
                    if d.seen.as_deref() != Some(&stamp) {
                        d.seen = None;
                        d.external = (get(&d.meta, "stamp") != stamp).then_some(stamp);
                    }
                    self.sync_watch();
                }
            }
            Msg::Version(res, auto) => {
                self.ui.available = false;
                self.ui.update = match res {
                    Ok(v) if v["available"] == true => {
                        self.ui.available = true;
                        format!("发现新版本 {}", get(&v, "tag"))
                    }
                    Ok(v) if v["missing"] == true => "尚未发布稳定版".into(),
                    Ok(_) => "当前已是最新版本".into(),
                    Err(e) => format!("检查失败 · {e}"),
                };
                if !auto || self.ui.available {
                    self.toast(self.ui.update.clone())
                }
            }
            Msg::Loaded(info, result) => self.loaded(info, result, w, cx),
            Msg::RestoreDone(info) => self.restored(info, w, cx),
            Msg::Preview(url, r) => {
                self.ui.fetching = None;
                if self.ui.cache.len() >= 80 {
                    self.ui.cache.clear()
                }
                if self.settings["onlinePreview"] == true {
                    self.ui.cache.insert(url, r);
                }
            }
            Msg::Tick => {
                let live = rf_glass::state(self.hwnd) == rf_glass::GlassState::Running;
                let mut redraw = live != self.ui.live;
                if self
                    .ui
                    .leave_menu
                    .is_some_and(|t| t.elapsed() >= Duration::from_millis(180))
                {
                    self.ui.leave_menu = None;
                    if actions::MENUS.iter().any(|m| m.0 == self.ui.menu) {
                        self.ui.menu.clear();
                        redraw = true;
                    }
                }
                self.ui.live = live;
                if self.dirty && !self.restoring && self.pending.is_empty() {
                    self.snapshot(w, cx);
                }
                if self
                    .ui
                    .tip
                    .as_ref()
                    .is_some_and(|(_, t)| t.elapsed().as_secs() >= 4)
                {
                    self.ui.tip = None;
                    redraw = true
                }
                if let Some((link, _, since)) = &self.ui.preview {
                    let ms = since.elapsed().as_millis();
                    if ms >= 300 && !self.ui.preview_shown {
                        self.ui.preview_shown = true;
                        redraw = true
                    }
                    if ms >= 520
                        && self.settings["onlinePreview"] == true
                        && self.ui.fetching.is_none()
                        && !self.ui.cache.contains_key(&link.url)
                    {
                        let url = link.url.clone();
                        self.ui.fetching = Some(url.clone());
                        let tx = self.tx.clone();
                        thread::spawn(move || {
                            let data = links::fetch(&url);
                            let _ = tx.try_send(Msg::Preview(url, data));
                        });
                    }
                }
                if get(&self.settings, "theme") == "system" && dark(&self.settings) != self.dark {
                    self.apply(w, cx);
                    redraw = true;
                }
                if !redraw {
                    return;
                }
            }
        }
        cx.notify()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_run_glass_preset() {
        let p = defaults();
        assert_eq!(p["theme"], "system");
        assert_eq!(p["glass"], true);
        assert_eq!(p["flatMaximized"], true);
        assert_eq!(p["uiSize"], 12);
        assert_eq!(p["codeSize"], 13);
        assert_eq!(p["lineHeight"], 1.6);
        for (key, value) in [
            ("frost", 60),
            ("refraction", 40),
            ("saturation", 50),
            ("tint", 35),
            ("hue", 185),
            ("wash", 30),
        ] {
            assert_eq!(p[key], value);
        }
    }
}
