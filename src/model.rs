use super::*;
pub fn same(a: &str, b: &str) -> bool {
    !a.is_empty() && a.eq_ignore_ascii_case(b)
}
pub fn base(p: &str) -> &str {
    p.rsplit(['/', '\\']).next().unwrap_or(p)
}
pub fn tabs(p: &Value) -> TabSize {
    TabSize {
        tab_size: (num(p, "tabSize") as usize).clamp(1, 8),
        hard_tabs: false,
    }
}
#[derive(Clone)]
pub struct Doc {
    pub id: usize,
    pub name: String,
    pub path: String,
    pub lang: String,
    pub meta: Value,
    pub enc: String,
    pub eol: String,
    pub clean: Rope,
    pub changed: bool,
    pub editor: Entity<EditorState>,
    pub locked: bool,
    pub external: Option<String>,
    pub seen: Option<String>,
}
impl Doc {
    pub fn modified(&self) -> bool {
        self.changed || self.meta["enc"] != self.enc || self.meta["eol"] != self.eol
    }
    fn snapshot(&self, cx: &App) -> Value {
        let e = self.editor.read(cx);
        json!({"path":self.path,"lang":self.lang,"enc":self.meta["enc"],"stamp":self.meta["stamp"],"pos":e.text().offset_to_offset_utf16(e.cursor())})
    }
}
pub fn editor(
    text: String,
    lang: &str,
    s: &Value,
    w: &mut Window,
    cx: &mut App,
) -> Entity<EditorState> {
    let language = syntax::key(lang);
    cx.new(|cx| {
        EditorState::new(w, cx)
            .language(language)
            .searchable(false)
            .context_menu(false)
            .soft_wrap(s["wrap"] == true)
            .line_number(s["lines"] == true)
            .folding(s["folds"] == true)
            .tab_size(tabs(s))
            .indent_with_tab(true)
            .default_value(text)
    })
}
impl Note {
    pub fn index(&self, id: usize) -> Option<usize> {
        self.docs.iter().position(|d| d.id == id)
    }
    pub fn doc(&self) -> Option<&Doc> {
        self.docs.iter().find(|d| d.id == self.active)
    }
    pub fn focus_doc(&self, w: &mut Window, cx: &mut Cx<Self>) {
        if !self.ui.home
            && let Some(d) = self.doc()
        {
            d.editor.update(cx, |e, c| e.focus(w, c))
        } else {
            w.focus(&self.focus, cx)
        }
    }
    pub fn select(&mut self, id: usize, w: &mut Window, cx: &mut Cx<Self>) {
        if self.index(id).is_none() {
            return;
        }
        self.ui.home = false;
        self.active = id;
        if let Some(pair) = &mut self.pair {
            if pair[1 - self.side] == id && pair[0] != pair[1] {
                self.side = 1 - self.side
            } else {
                pair[self.side] = id
            }
            if pair[0] != pair[1] {
                self.mirror = None
            }
        }
        self.ui.preview = None;
        self.ui.search.clear();
        self.dirty = true;
        self.ensure_tab(w);
        self.focus_doc(w, cx);
    }
    pub fn split(&mut self, mirror: bool, w: &mut Window, cx: &mut Cx<Self>) {
        if self.pair.is_some() && !mirror {
            self.pair = None;
            self.mirror = None;
        } else if let Some(d) = self.doc() {
            let other = if mirror {
                None
            } else {
                self.docs.iter().find(|x| x.id != self.active)
            };
            let right = other.map(|d| d.id).unwrap_or(self.active);
            self.mirror = if right == self.active {
                Some(editor(
                    d.editor.read(cx).text().to_string(),
                    &d.lang,
                    &self.settings,
                    w,
                    cx,
                ))
            } else {
                None
            };
            self.pair = Some([self.active, right]);
        }
        self.side = 0;
        self.dirty = true;
        self.focus_doc(w, cx)
    }
    pub fn new_doc(&mut self, w: &mut Window, cx: &mut Cx<Self>) {
        self.make(
            json!({"enc":"UTF-8","eol":"CRLF","stamp":"missing"}),
            &Value::Null,
            w,
            cx,
        )
    }
    fn make(&mut self, mut v: Value, info: &Value, w: &mut Window, cx: &mut Cx<Self>) {
        let path = get(&v, "path").to_owned();
        let id = {
            let mut h = self.hub.borrow_mut();
            h.next += 1;
            h.next
        };
        let name = if path.is_empty() {
            format!("未命名 {id}")
        } else {
            base(&path).to_owned()
        };
        let lang = if get(info, "lang").is_empty() {
            syntax::detect(&name)
        } else {
            get(info, "lang")
        }
        .to_owned();
        let raw = if let Value::String(t) = v["text"].take() {
            t
        } else {
            String::new()
        };
        let text = if raw.contains('\r') {
            raw.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            raw
        };
        let ed = editor(text, &lang, &self.settings, w, cx);
        let clean = ed.read(cx).text().clone();
        let pos = clean.offset_utf16_to_offset(info["pos"].as_u64().unwrap_or(0) as usize);
        if pos != 0 {
            ed.update(cx, |e, c| e.set_selected_range(pos..pos, c))
        }
        let doc = Doc {
            id,
            name,
            path,
            lang,
            enc: get(&v, "enc").into(),
            eol: get(&v, "eol").into(),
            meta: v,
            clean,
            changed: false,
            editor: ed,
            locked: false,
            external: None,
            seen: None,
        };
        self.add(doc, w, cx)
    }
    pub fn add(&mut self, doc: Doc, w: &mut Window, cx: &mut Cx<Self>) {
        let id = doc.id;
        let change = cx.subscribe_in(&doc.editor, w, move |a, ed, event: &InputEvent, w, cx| {
            let Some(i) = a.index(id) else { return };
            match event {
                InputEvent::Change => {
                    let text = ed.read(cx).text();
                    a.docs[i].changed = text != &a.docs[i].clean;
                    if a.pair == Some([id, id])
                        && let Some(m) = &a.mirror
                    {
                        let value = text.to_string();
                        m.update(cx, |e, c| {
                            let offset = e.scroll_offset();
                            e.set_value(value, w, c);
                            e.set_scroll_offset(offset, c)
                        });
                    }
                    a.ui.preview = None;
                    a.dirty = true;
                }
                InputEvent::Focus => {
                    if let Some(pair) = a.pair
                        && let Some(side) = pair.iter().position(|&j| j == id)
                    {
                        a.side = side;
                        a.active = id;
                        a.dirty = true
                    }
                }
                _ => {}
            }
            cx.notify()
        });
        let observe = cx.observe(&doc.editor, move |a, _, cx| {
            if a.active == id || a.pair.is_some_and(|p| p.contains(&id)) {
                cx.notify()
            }
        });
        self.subs.insert(id, vec![change, observe]);
        self.docs.push(doc);
        self.select(id, w, cx);
        self.sync_watch()
    }
    pub fn sync_watch(&self) {
        let mut h = self.hub.borrow_mut();
        if let Some(slot) = h.windows.get_mut(&self.hwnd) {
            slot.paths = self
                .docs
                .iter()
                .filter(|d| !d.path.is_empty())
                .map(|d| {
                    (
                        d.path.clone(),
                        d.external
                            .clone()
                            .or_else(|| d.seen.clone())
                            .unwrap_or_else(|| get(&d.meta, "stamp").into()),
                    )
                })
                .collect();
            h.watch();
        }
    }
    pub fn snapshot(&mut self, w: &Window, cx: &App) {
        self.dirty = false;
        placement::capture(w, self.hwnd, &mut self.geo, cx);
        let tabs = self
            .docs
            .iter()
            .filter(|d| !d.path.is_empty())
            .map(|d| d.snapshot(cx))
            .collect::<Vec<_>>();
        let panes = self
            .pair
            .map(|pair| {
                pair.map(|id| {
                    self.docs
                        .iter()
                        .find(|d| d.id == id)
                        .map(|d| d.path.clone())
                        .unwrap_or_default()
                })
            })
            .filter(|p| p.iter().all(|s| !s.is_empty()));
        let snap = json!({"window":self.geo,"tabs":tabs,"panes":panes,"ratio":self.ratio,"active":self.doc().map(|d|&d.path)});
        let mut hub = self.hub.borrow_mut();
        if let Some(slot) = hub.windows.get_mut(&self.hwnd) {
            slot.snapshot = snap
        }
        if let Err(e) = hub.persist(self.hwnd) {
            drop(hub);
            self.toast(format!("会话未保存 · {e}"))
        }
    }
    fn remember(&self, path: &str) {
        let mut h = self.hub.borrow_mut();
        if h.prefs["remember"] == true {
            h.recent.retain(|p| !same(p, path));
            h.recent.insert(0, path.into());
            h.recent.truncate(40);
        }
    }
    fn read(tx: &Sender, info: Value) {
        let path = Path::new(get(&info, "path"));
        let enc = if info["stamp"].is_string() && info["stamp"] != document::stamp(path) {
            ""
        } else {
            get(&info, "enc")
        };
        let data = document::read(path, enc);
        let _ = tx.send_blocking(Msg::Loaded(info, data));
    }
    pub fn boot(&mut self, mut store: Value) {
        self.restoring = true;
        let tx = self.tx.clone();
        let restore = self.settings["restore"] == true;
        thread::spawn(move || {
            if restore && let Value::Array(tabs) = store["tabs"].take() {
                for mut info in tabs {
                    if !get(&info, "path").is_empty() {
                        info["restore"] = json!(true);
                        Self::read(&tx, info)
                    }
                }
            }
            let _ = tx.send_blocking(Msg::RestoreDone(store));
        });
    }
    pub fn restored(&mut self, info: Value, w: &mut Window, cx: &mut Cx<Self>) {
        self.restoring = false;
        let find = |p: &Value| {
            self.docs
                .iter()
                .find(|d| same(&d.path, p.as_str().unwrap_or("")))
                .map(|d| d.id)
        };
        let active = find(&info["active"]);
        if let (Some(l), Some(r)) = (find(&info["panes"][0]), find(&info["panes"][1])) {
            self.active = l;
            if l == r {
                self.split(true, w, cx)
            } else {
                self.pair = Some([l, r])
            }
        }
        if let Some(id) = active {
            self.select(id, w, cx)
        }
        self.open(
            serde_json::from_value(info["paths"].clone()).unwrap_or_default(),
            "",
            w,
            cx,
        )
    }
    pub fn open(&mut self, paths: Vec<String>, enc: &str, w: &mut Window, cx: &mut Cx<Self>) {
        let mut list = vec![];
        for p in paths {
            if let Some(d) = self.docs.iter().find(|d| same(&d.path, &p)) {
                self.select(d.id, w, cx);
                continue;
            }
            if let Some(owner) = self.hub.borrow().owner(&p) {
                let _ = self.hub.borrow().windows[&owner].tx.try_send(Msg::Wake(p));
                continue;
            }
            if self.pending.iter().any(|i| same(i, &p)) {
                continue;
            }
            self.pending.push(p.clone());
            list.push(json!({"path":p,"enc":enc}));
        }
        if !list.is_empty() {
            let tx = self.tx.clone();
            thread::spawn(move || {
                for info in list {
                    Self::read(&tx, info)
                }
            });
        }
    }
    pub fn loaded(&mut self, info: Value, data: Result<Value>, w: &mut Window, cx: &mut Cx<Self>) {
        let p = get(&info, "path");
        self.pending.retain(|i| !same(p, i));
        if self.hub.borrow().owner(p).is_some() {
            return;
        }
        match data {
            Ok(v) => {
                if info["restore"] != true {
                    self.remember(p)
                }
                self.make(v, &info, w, cx)
            }
            Err(e) => self.toast(format!("{} · {e:#}", base(p))),
        }
    }
    pub fn remove(&mut self, id: usize, w: &mut Window, cx: &mut Cx<Self>) {
        if let Some(index) = self.index(id) {
            self.docs.remove(index);
            self.subs.remove(&id);
            if let Some(p) = self.pair
                && p.contains(&id)
            {
                self.pair = None;
                self.mirror = None;
                self.active = if p[0] == id { p[1] } else { p[0] };
            }
            if self.active == id {
                self.active = self
                    .docs
                    .get(index)
                    .or(self.docs.last())
                    .map_or(0, |d| d.id)
            }
            self.dirty = true;
            self.ui.search.clear();
            self.ui.preview = None;
            self.ensure_tab(w);
            self.focus_doc(w, cx);
            self.sync_watch()
        }
    }
    pub fn detach(&mut self, id: usize, w: &mut Window, cx: &mut Cx<Self>) -> Result<()> {
        let Some(i) = self.index(id) else {
            return Ok(());
        };
        let mut geo = self.geo.clone();
        geo["maximized"] = json!(false);
        for k in ["left", "top"] {
            geo[k] = json!(num(&geo, k) + 34.)
        }
        frame(
            self.hub.clone(),
            json!({"window":geo}),
            Some(self.docs[i].clone()),
            cx,
        )?;
        self.remove(id, w, cx);
        Ok(())
    }
}

use rfd::{MessageButtons as Buttons, MessageDialog, MessageDialogResult as Answer};
// Dialogs run on an STA worker. A nested Windows message loop on the
// render thread can otherwise reenter GPUI with a window already borrowed.
// Each answer resumes exactly one operation; cancellation aborts the batch.
pub enum Op {
    Check(usize),
    Remove(usize),
    Exit,
    Continue,
    Pick(String),
    Open(Vec<String>, String),
    Reload(usize, String, bool),
    Save(usize, bool),
    Write(usize, String, bool, bool),
}
impl Note {
    fn dialog(&mut self, f: impl FnOnce() -> Option<Op> + Send + 'static) {
        let tx = self.tx.clone();
        self.modal = true;
        thread::spawn(move || {
            let result = f();
            let _ = tx.try_send(Msg::Dialog(result));
        });
    }
    fn confirm(&mut self, w: &Window, text: String, op: Op) {
        let dlg = MessageDialog::new()
            .set_parent(w)
            .set_title("GlassNote")
            .set_description(text)
            .set_buttons(Buttons::OkCancel);
        self.dialog(move || (dlg.show() == Answer::Ok).then_some(op));
    }
    pub fn start(&mut self, ops: impl IntoIterator<Item = Op>, w: &mut Window, cx: &mut Cx<Self>) {
        if !self.modal {
            self.ops.extend(ops);
            self.resume(Some(Op::Continue), w, cx)
        }
    }
    pub fn resume(&mut self, result: Option<Op>, w: &mut Window, cx: &mut Cx<Self>) {
        self.modal = false;
        if let Some(op) = result {
            self.ops.push_front(op)
        } else {
            self.ops.clear()
        }
        while !self.modal
            && !self.closed
            && let Some(op) = self.ops.pop_front()
        {
            if let Err(e) = self.perform(op, w, cx) {
                self.ops.clear();
                self.toast(format!("{e:#}"));
                break;
            }
        }
        cx.notify()
    }
    fn perform(&mut self, op: Op, w: &mut Window, cx: &mut Cx<Self>) -> Result<()> {
        match op {
            Op::Continue => {}
            Op::Remove(id) => self.remove(id, w, cx),
            Op::Exit => self.quit(w, cx),
            Op::Pick(enc) => {
                let dlg = rfd::FileDialog::new().set_parent(&*w);
                self.dialog(move || {
                    Some(Op::Open(
                        dlg.pick_files()?
                            .into_iter()
                            .map(|p| p.to_string_lossy().into_owned())
                            .collect(),
                        enc,
                    ))
                });
            }
            Op::Open(paths, enc) => self.open(paths, &enc, w, cx),
            Op::Check(id) => {
                let Some(i) = self.index(id) else {
                    return Ok(());
                };
                let d = &self.docs[i];
                if d.modified() {
                    let dlg = MessageDialog::new()
                        .set_parent(&*w)
                        .set_title("GlassNote · 未保存的更改")
                        .set_description(format!(
                            "是否保存对「{}」的更改？\n选择“否”将丢弃这些更改。",
                            d.name
                        ))
                        .set_buttons(Buttons::YesNoCancel);
                    self.dialog(move || match dlg.show() {
                        Answer::Yes => Some(Op::Save(id, false)),
                        Answer::No => Some(Op::Continue),
                        _ => None,
                    });
                }
            }
            Op::Save(id, as_new) => {
                let Some(i) = self.index(id) else {
                    return Ok(());
                };
                let d = &self.docs[i];
                if as_new || d.path.is_empty() {
                    let mut dlg = rfd::FileDialog::new().set_parent(&*w).set_file_name(
                        if d.path.is_empty() {
                            format!("{}.txt", d.name)
                        } else {
                            d.name.clone()
                        },
                    );
                    if let Some(p) = Path::new(&d.path).parent() {
                        dlg = dlg.set_directory(p)
                    }
                    self.dialog(move || {
                        Some(Op::Write(
                            id,
                            dlg.save_file()?.to_string_lossy().into_owned(),
                            false,
                            false,
                        ))
                    });
                } else {
                    self.ops
                        .push_front(Op::Write(id, d.path.clone(), false, false))
                }
            }
            Op::Reload(id, enc, consent) => {
                let Some(i) = self.index(id) else {
                    return Ok(());
                };
                if self.docs[i].modified() && !consent {
                    self.confirm(
                        w,
                        "从磁盘重新读取会丢弃未保存的更改。继续吗？".into(),
                        Op::Reload(id, enc, true),
                    );
                } else {
                    self.reload(i, &enc, w, cx)?
                }
            }
            Op::Write(id, path, unify, force) => {
                let i = self.index(id).context("文档已关闭")?;
                let d = &self.docs[i];
                let other = !same(&path, &d.path);
                anyhow::ensure!(
                    !other || self.hub.borrow().owner(&path).is_none(),
                    "该文件已在另一个标签中打开"
                );
                if d.meta["mixed"] == true && !unify {
                    self.confirm(
                        w,
                        format!("文件中混用了换行符，保存时将统一为 {}。继续吗？", d.eol),
                        Op::Write(id, path, true, false),
                    );
                    return Ok(());
                }
                let mut args = json!({"path":path,"eol":d.eol,"enc":d.enc,"stamp":d.meta["stamp"],"digest":d.meta["digest"]});
                if other {
                    args["stamp"] = json!("missing");
                    args["digest"] = Value::Null;
                }
                let clean = d.editor.read(cx).text().clone();
                args["text"] = Value::String(clean.to_string());
                args["force"] = json!(force);
                let result = document::save(&args)?;
                if result["conflict"] == true {
                    self.confirm(
                        w,
                        format!(
                            "{} 已存在、被改动或移走。确定要用当前内容覆盖或重新创建吗？",
                            base(&path)
                        ),
                        Op::Write(id, path, true, true),
                    );
                    return Ok(());
                }
                let d = &mut self.docs[i];
                d.clean = clean;
                d.changed = false;
                d.external = None;
                d.seen = None;
                d.meta = result;
                d.meta["enc"] = json!(d.enc);
                d.meta["eol"] = json!(d.eol);
                if other {
                    if d.lang == syntax::detect(&d.name) {
                        d.lang = syntax::detect(&path).into();
                        d.editor
                            .update(cx, |e, c| e.set_highlighter(syntax::key(&d.lang), c));
                    }
                    d.name = base(&path).into();
                    d.path = path.clone();
                    self.remember(&path);
                }
                self.sync_watch();
                self.dirty = true;
                self.toast("已保存");
            }
        }
        Ok(())
    }
    fn reload(&mut self, i: usize, enc: &str, w: &mut Window, cx: &mut Cx<Self>) -> Result<()> {
        let d = &self.docs[i];
        anyhow::ensure!(!d.path.is_empty(), "请先保存文档");
        let mut result = document::read(Path::new(&d.path), enc)?;
        let text = get(&result, "text")
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        result["text"] = Value::Null;
        let d = &mut self.docs[i];
        d.editor.update(cx, |e, c| {
            let pos = e.cursor();
            e.set_value(text.clone(), w, c);
            let p = e
                .text()
                .clip_offset(pos.min(e.text().len()), gpui_sum_tree::Bias::Left);
            e.set_selected_range(p..p, c)
        });
        if let Some(m) = &self.mirror {
            m.update(cx, |e, c| e.set_value(text, w, c))
        }
        d.clean = d.editor.read(cx).text().clone();
        d.enc = get(&result, "enc").into();
        d.eol = get(&result, "eol").into();
        d.changed = false;
        d.external = None;
        d.seen = None;
        d.meta = result;
        self.sync_watch();
        self.dirty = true;
        Ok(())
    }
    fn quit(&mut self, w: &mut Window, cx: &mut Cx<Self>) {
        if !self.restoring {
            self.snapshot(w, cx)
        }
        self.closed = true;
        let mut h = self.hub.borrow_mut();
        h.windows.remove(&self.hwnd);
        h.watch();
        if let Some((&id, _)) = h.windows.iter().next() {
            h.focused = id;
            let _ = h.persist(id);
        }
        system::cloak(self.hwnd, true);
        rf_glass::set_opening(self.hwnd, false);
        rf_glass::detach(self.hwnd);
        w.remove_window();
        if h.windows.is_empty() {
            cx.quit()
        }
    }
    pub fn apply(&mut self, w: &mut Window, cx: &mut Cx<Self>) {
        let s = &self.settings;
        if dark(s) != self.dark || Theme::global(cx).font_family.as_ref() != get(s, "uiFont") {
            self.dark = dark(s);
            set_theme(self.dark, s, cx)
        }
        let mut params = s.clone();
        params["dark"] = json!(self.dark);
        system::look(self.hwnd, &params);
        if s["onlinePreview"] != true {
            self.ui.cache.clear()
        }
        if self.ui.slider.is_some() {
            self.dirty = true;
            return;
        }
        for e in self
            .docs
            .iter()
            .map(|d| &d.editor)
            .chain(self.mirror.iter())
        {
            e.update(cx, |e, c| {
                e.set_line_number(s["lines"] == true, w, c);
                e.set_soft_wrap(s["wrap"] == true, w, c);
                e.set_folding(s["folds"] == true, w, c);
                e.set_tab_size(tabs(s), c);
            });
        }
        self.dirty = true;
    }
    pub fn configure(&mut self, key: &str, v: Value, w: &mut Window, cx: &mut Cx<Self>) {
        if self.settings[key] == v {
            return;
        }
        self.settings[key] = v;
        {
            let mut h = self.hub.borrow_mut();
            h.prefs = self.settings.clone();
            if self.settings["remember"] != true {
                h.recent.clear()
            }
            for (&id, slot) in &h.windows {
                if id != self.hwnd {
                    let _ = slot.tx.try_send(Msg::Config);
                }
            }
        }
        self.apply(w, cx);
        cx.notify()
    }
}
