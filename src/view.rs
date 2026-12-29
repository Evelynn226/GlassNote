use super::*;
use crate::actions::{MENUS, label};
use gpui::{
    AnyElement, AssetSource, ExternalPaths, FontWeight, Hsla, Stateful, WindowControlArea, img, svg,
};
use std::borrow::Cow;
pub struct Assets;
fn format_png(path: &str) -> Option<&'static [u8]> {
    Some(include!(concat!(env!("OUT_DIR"), "/icons.rs")))
}
impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == "note.png" {
            return Ok(Some(Cow::Borrowed(include_bytes!("../assets/note.png"))));
        }
        if path == "lake.svg" {
            return Ok(Some(Cow::Borrowed(include_bytes!("../assets/lake.svg"))));
        }
        if let Some(data) = format_png(path) {
            return Ok(Some(Cow::Borrowed(data)));
        }
        gpui_kit_assets::AllAssets.load(path)
    }
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit_assets::AllAssets.list(path)
    }
}
fn row() -> Div {
    div().flex().items_center()
}
fn col() -> Div {
    div().flex().flex_col()
}
fn grow() -> Div {
    div().flex_1().min_w_0()
}
#[derive(IntoElement)]
struct Glyph(String, f32);
impl RenderOnce for Glyph {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        svg()
            .path(self.0)
            .size(px(self.1))
            .text_color(w.text_style().color)
            .flex_shrink_0()
    }
}
fn icon(name: &str, n: f32) -> impl IntoElement {
    Glyph(format!("icons/{name}.svg"), n)
}
fn line(s: impl Into<SharedString>) -> Div {
    div().min_w_0().truncate().child(s.into())
}
fn rect(x: f32, y: f32, width: f32, height: f32) -> Div {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(width))
        .h(px(height))
}
fn width(w: &Window) -> f32 {
    w.viewport_size().width.into()
}
fn height(w: &Window) -> f32 {
    w.viewport_size().height.into()
}
fn gap(n: f32) -> Div {
    div().w(px(n)).flex_shrink_0()
}
fn dim(s: &Value) -> f32 {
    num(s, "uiSize").clamp(10., 15.)
}
impl Note {
    fn fg(&self) -> Hsla {
        rgb(if self.dark { 0xe4e6e8 } else { 0x262930 }).into()
    }
    fn muted(&self) -> Hsla {
        rgb(if self.dark { 0xa7acb2 } else { 0x626873 }).into()
    }
    fn accent(&self) -> Hsla {
        rgb(if self.dark { 0x91d8c6 } else { 0x11765f }).into()
    }
    fn over(&self) -> Hsla {
        rgba(if self.dark { 0xffffff18 } else { 0x18263812 }).into()
    }
    fn active_bg(&self) -> Hsla {
        rgba(if self.dark { 0xffffff1e } else { 0xffffffcc }).into()
    }
    fn border(&self) -> Hsla {
        rgba(if self.dark { 0xffffff1c } else { 0x1826381b }).into()
    }
    fn surface(&self) -> Hsla {
        rgba(if self.dark { 0x28292cfa } else { 0xf9fafbfa }).into()
    }
    fn bg(&self) -> Hsla {
        let mut color: Hsla = rgb(if self.dark { 0x202123 } else { 0xf6f7f8 }).into();
        if self.ui.live && self.settings["glass"] == true {
            color.h = num(&self.settings, "hue") / 360.;
            color.s = if self.dark { 0.035 } else { 0.13 };
            color.a = 0.35 + num(&self.settings, "wash") * 0.0064;
        }
        color
    }
    fn button(&self, cmd: &str, cx: &Cx<Self>) -> Stateful<Div> {
        let action = cmd.to_owned();
        let hover = self.over();
        row()
            .id(SharedString::from(cmd.to_owned()))
            .h(px(30.))
            .rounded(px(7.))
            .cursor_pointer()
            .justify_center()
            .flex_shrink_0()
            .gap(px(7.))
            .whitespace_nowrap()
            .hover(move |x| x.bg(hover))
            .on_click(cx.listener(move |a, _, w, cx| a.action(&action, w, cx)))
    }
    fn btn(&self, cmd: &str, name: impl Into<SharedString>, cx: &Cx<Self>) -> Stateful<Div> {
        self.button(cmd, cx).px(px(10.)).child(line(name))
    }
    fn tool(&self, cmd: &str, glyph: &str, cx: &Cx<Self>) -> Stateful<Div> {
        let glyph = if glyph.is_empty() {
            label(cmd).2
        } else {
            glyph
        };
        let hint = label(cmd).0;
        let selected = matches!(cmd, "wrap" | "lock" | "split") && self.checked(cmd);
        self.button(cmd, cx)
            .w(px(32.))
            .child(icon(glyph, 16.))
            .when(selected, |b| b.bg(self.over()).text_color(self.accent()))
            .when(!hint.is_empty(), |b| {
                b.tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(hint).build(w, cx))
            })
    }
    pub fn show_menu(&mut self, index: usize) {
        let Some(bounds) = self.ui.menu_buttons.borrow().get(index).copied() else {
            return;
        };
        self.ui.menu = MENUS[index].0.into();
        self.ui.anchor = [bounds.left().into(), bounds.bottom().into()];
        self.ui.preview = None;
        self.ui.leave_menu = None;
    }
    fn title(&self, w: &Window, cx: &Cx<Self>) -> Div {
        let mut bar = row()
            .h(px(44.))
            .px(px(9.))
            .flex_shrink_0()
            .gap(px(2.))
            .child(gap(5.))
            .child(img("note.png").size(px(23.)))
            .child(gap(5.))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(15.))
                    .child("GlassNote"),
            )
            .child(gap(9.));
        let targets = self.ui.menu_buttons.clone();
        let mut menus = row()
            .gap(px(2.))
            .on_children_prepainted(move |bounds, _, _| {
                *targets.borrow_mut() = bounds;
            });
        for (id, text, _) in MENUS {
            menus = menus.child(
                self.btn(&format!("menu:{id}"), *text, cx)
                    .px(px(8.))
                    .when(self.ui.menu == *id, |b| {
                        b.bg(rgba(0x36b89635)).text_color(self.accent())
                    }),
            )
        }
        bar = bar
            .child(menus)
            .child(grow().h_full().window_control_area(WindowControlArea::Drag));
        if width(w) > 820. {
            for cmd in ["open", "save", "find", "wrap"] {
                bar = bar.child(self.tool(cmd, "", cx))
            }
            bar = bar.child(gap(6.))
        }
        bar = bar
            .child(self.tool("theme", if self.dark { "sun" } else { "moon" }, cx))
            .child(self.tool("settings", "", cx))
            .child(gap(8.));
        for (key, glyph) in [
            ("min", "minus"),
            ("max", if w.is_maximized() { "copy" } else { "square" }),
            ("quit", "x"),
        ] {
            bar = bar.child(
                self.button(key, cx)
                    .w(px(40.))
                    .child(icon(glyph, 15.))
                    .when(key == "quit", |b| {
                        b.hover(|s| s.bg(rgb(0xd64646)).text_color(rgb(0xffffff)))
                    }),
            )
        }
        bar
    }
    pub fn capacity(&self, w: &Window) -> usize {
        (((width(w) - 225.) / 138.).floor() as usize).max(1)
    }
    pub fn ensure_tab(&mut self, w: &Window) {
        let cap = self.capacity(w);
        let i = self.index(self.active).unwrap_or(0);
        self.ui.tab_start = self
            .ui
            .tab_start
            .clamp((i + 1).saturating_sub(cap), i)
            .min(self.docs.len().saturating_sub(cap))
    }
    fn tab_width(&self, w: &Window) -> f32 {
        ((width(w) - 225.) / self.docs.len().min(self.capacity(w)).max(1) as f32).min(193.)
    }
    fn strip(&self, w: &Window, cx: &Cx<Self>) -> Div {
        let tw = self.tab_width(w);
        let mut bar = row()
            .h(px(40.))
            .flex_shrink_0()
            .px(px(10.))
            .gap(px(3.))
            .border_b_1()
            .border_color(self.border())
            .on_scroll(cx.listener(|a, e: &gpui::ScrollEvent, w, cx| {
                let d = e.delta.pixel_delta(px(20.));
                a.action(
                    if d.y + d.x < px(0.) {
                        "tabRight"
                    } else {
                        "tabLeft"
                    },
                    w,
                    cx,
                )
            }));
        bar = bar.child(
            self.tool("home", "", cx)
                .when(self.ui.home || self.docs.is_empty(), |b| {
                    b.bg(self.over()).text_color(self.accent())
                }),
        );
        for (index, d) in self
            .docs
            .iter()
            .enumerate()
            .skip(self.ui.tab_start)
            .take(self.capacity(w))
        {
            let id = d.id;
            let active = !self.ui.home && id == self.active;
            let hover = self.over();
            let mut tab = row()
                .id(("tab", id))
                .w(px(tw - 3.))
                .h(px(33.))
                .rounded(px(8.))
                .gap(px(7.))
                .pl(px(10.))
                .pr(px(3.))
                .border_b_2()
                .border_color(gpui::transparent_black())
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .when(active, |t| {
                    t.bg(self.active_bg())
                        .border_b_2()
                        .border_color(if self.dark {
                            rgba(0xffffff8c)
                        } else {
                            rgba(0x17675f99)
                        })
                })
                .when(self.ui.target == Some(index), |t| {
                    t.border_1().border_color(self.accent())
                })
                .when(!active, |t| {
                    t.text_color(if self.dark {
                        rgb(0xd3d7db)
                    } else {
                        rgb(0x454953)
                    })
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |a, e: &MouseDownEvent, w, cx| {
                        a.select(id, w, cx);
                        a.ui.drag = Some((id, e.position));
                        cx.notify()
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |a, e: &MouseDownEvent, w, cx| {
                        a.select(id, w, cx);
                        a.popup("tab", e.position);
                        cx.notify()
                    }),
                )
                .on_mouse_down(
                    MouseButton::Middle,
                    cx.listener(move |a, _, w, cx| a.action(&format!("close:{id}"), w, cx)),
                )
                .child(
                    img(formats::tab_icon(&d.name))
                        .size(px(19.))
                        .flex_shrink_0(),
                )
                .child(line(d.name.clone()).flex_1());
            if d.locked {
                tab = tab.child(icon("lock-keyhole", 12.))
            }
            if d.modified() || d.external.is_some() {
                tab = tab.child(
                    div()
                        .rounded_full()
                        .size(px(6.))
                        .bg(if d.external.is_some() {
                            rgb(0xe6a056).into()
                        } else {
                            self.accent()
                        }),
                )
            }
            bar = bar.child(
                tab.child(
                    self.tool(&format!("close:{id}"), "x", cx)
                        .size(px(22.))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                ),
            )
        }
        bar = bar
            .child(self.tool("new", "plus", cx))
            .child(grow().h_full().window_control_area(WindowControlArea::Drag));
        if self.docs.len() > self.capacity(w) {
            bar = bar
                .child(self.tool("tabLeft", "chevron-left", cx))
                .child(self.tool("tabRight", "chevron-right", cx))
        }
        bar.child(self.tool("split", "", cx))
            .child(self.tool("all", "", cx))
    }
    fn home(&self, cx: &Cx<Self>) -> Div {
        let mut top = row()
            .w_full()
            .h(px(156.))
            .rounded(px(16.))
            .overflow_hidden()
            .relative()
            .flex_shrink_0()
            .bg(if self.dark {
                rgb(0x363e44)
            } else {
                rgb(0xdce8e7)
            })
            .child(
                img("lake.svg")
                    .absolute()
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover)
                    .opacity(if self.dark { 0.28 } else { 0.68 }),
            )
            .child(
                col()
                    .pl(px(34.))
                    .gap(px(19.))
                    .child(
                        div()
                            .text_size(px(26.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("欢迎使用 GlassNote"),
                    )
                    .child(
                        row()
                            .gap(px(10.))
                            .child(
                                self.btn("open", "打开文件", cx)
                                    .bg(rgb(0x177c69))
                                    .text_color(rgb(0xffffff))
                                    .child(icon("folder-open", 15.))
                                    .hover(|s| s.bg(rgb(0x24927d))),
                            )
                            .child(
                                self.btn("new", "新建文档", cx)
                                    .bg(self.active_bg())
                                    .child(icon("plus", 15.)),
                            ),
                    ),
            );
        if self.restoring || !self.pending.is_empty() {
            top = top.child(grow()).child("正在打开…").child(gap(25.))
        }
        let mut left = col().flex_1().min_w_0().gap(px(5.)).child(
            row()
                .gap(px(8.))
                .child(icon("clock", 17.))
                .child(div().font_weight(FontWeight::SEMIBOLD).child("最近打开"))
                .child(grow())
                .child(self.btn("clear", "清空记录", cx).text_color(self.muted())),
        );
        let h = self.hub.borrow();
        if h.recent.is_empty() {
            left = left.child(
                div()
                    .pt(px(16.))
                    .text_color(self.muted())
                    .child("将文件拖到此窗口，或按 Ctrl + O 打开"),
            )
        }
        for p in &h.recent {
            left = left.child(
                self.button(&format!("recent:{p}"), cx)
                    .h(px(48.))
                    .px(px(9.))
                    .gap(px(12.))
                    .child(img(formats::icon(p)).size(px(28.)))
                    .child(
                        col()
                            .min_w_0()
                            .flex_1()
                            .child(line(base(p).to_owned()))
                            .child(line(p.clone()).text_size(px(11.)).text_color(self.muted())),
                    ),
            )
        }
        let mut right = col().w(px(225.)).gap(px(6.)).child(
            row()
                .h(px(30.))
                .gap(px(8.))
                .child(icon("keyboard", 17.))
                .child(div().font_weight(FontWeight::SEMIBOLD).child("快捷操作")),
        );
        for cmd in ["new", "open", "choose", "settings", "about"] {
            let (text, key, glyph) = label(cmd);
            right = right.child(
                self.button(cmd, cx)
                    .px(px(9.))
                    .h(px(39.))
                    .child(icon(glyph, 16.))
                    .child(text)
                    .child(grow())
                    .child(div().text_color(self.muted()).child(key)),
            )
        }
        col().size_full().items_center().child(
            col()
                .id("start")
                .overflow_y_scroll()
                .w_full()
                .max_w(px(900.))
                .px(px(26.))
                .py(px(35.))
                .gap(px(25.))
                .child(top)
                .child(div().flex().gap(px(32.)).child(left).child(right)),
        )
    }
    fn status_bar(&self, cx: &Cx<Self>) -> Div {
        let mut bar = row()
            .h(px(29.))
            .flex_shrink_0()
            .border_t_1()
            .border_color(self.border())
            .px(px(10.))
            .text_size(px(dim(&self.settings).min(13.)))
            .text_color(self.muted());
        if !self.ui.home
            && let Some(d) = self.doc()
        {
            let e = d.editor.read(cx);
            let p = e.cursor_position();
            let sel = e.selected_range();
            let s = e.text();
            bar = bar
                .child(
                    line(if d.path.is_empty() {
                        d.name.clone()
                    } else {
                        d.path.clone()
                    })
                    .flex_1(),
                )
                .child(self.btn(
                    "goto",
                    format!(
                        "行 {}   列 {}{}",
                        p.line + 1,
                        p.character + 1,
                        if sel.is_empty() {
                            String::new()
                        } else {
                            format!(
                                "   选中 {}",
                                s.offset_to_offset_utf16(sel.end)
                                    - s.offset_to_offset_utf16(sel.start)
                            )
                        }
                    ),
                    cx,
                ))
                .child(line(format!(
                    "{} 字符  ·  {} 行",
                    s.len_utf16(),
                    s.lines_len()
                )))
                .child(self.btn("language", d.lang.clone(), cx))
                .child(self.btn("encoding", d.enc.clone(), cx))
                .child(self.btn("eol", d.eol.clone(), cx))
                .child(self.tool(
                    "lock",
                    if d.locked {
                        "lock-keyhole"
                    } else {
                        "lock-keyhole-open"
                    },
                    cx,
                ))
        } else {
            bar = bar.child(grow()).child("GlassNote  1.0.0")
        }
        bar
    }
}

impl Note {
    fn popup(&mut self, name: &str, p: Pt) {
        self.ui.menu = name.into();
        self.ui.anchor = [p.x.into(), p.y.into()];
        self.ui.preview = None
    }
    pub fn cancel_drag(&mut self) {
        self.ui.drag = None;
        self.ui.target = None;
        self.ui.tear = false;
        self.ui.resizing = false;
        self.ui.slider = None;
    }
    fn editor_at(&self, p: Pt, cx: &App) -> Option<(usize, Entity<EditorState>)> {
        if self.ui.home {
            return None;
        }
        let ids = self.pair.unwrap_or([self.active, 0]);
        for (side, id) in ids.into_iter().enumerate() {
            let d = &self.docs[self.index(id)?];
            let ed = if side == 1 {
                self.mirror.as_ref().unwrap_or(&d.editor)
            } else {
                &d.editor
            };
            if ed.read(cx).hit_test(p).is_some() {
                return Some((side, ed.clone()));
            }
        }
        None
    }
    fn link(&self, p: Pt, cx: &App) -> Option<links::Link> {
        if !self.ui.panel.is_empty() || !self.ui.menu.is_empty() {
            return None;
        }
        let (_, ed) = self.editor_at(p, cx)?;
        links::hit(ed.read(cx), p, cx)
    }
    fn down(&mut self, e: &MouseDownEvent, _: &mut Window, cx: &mut Cx<Self>) {
        // Hover menus are non-modal during the pointer-leave grace period.
        if MENUS.iter().any(|m| m.0 == self.ui.menu)
            && !self
                .ui
                .menu_rect
                .get()
                .is_some_and(|r| r.contains(&e.position))
        {
            self.ui.menu.clear();
            self.ui.leave_menu = None;
            cx.notify();
        }
        if !self.ui.panel.is_empty() || !self.ui.menu.is_empty() {
            return;
        }
        self.ui.press = None;
        if let Some((side, ed)) = self.editor_at(e.position, cx) {
            if let Some(pair) = self.pair {
                self.side = side;
                self.active = pair[side];
                self.dirty = true
            }
            if e.button == MouseButton::Right {
                self.popup("context", e.position);
                cx.stop_propagation();
            } else if e.button == MouseButton::Left {
                self.ui.press =
                    links::hit(ed.read(cx), e.position, cx).map(|link| (link, e.position));
            }
            self.ui.preview = None;
            cx.notify()
        }
    }
    fn motion(&mut self, e: &MouseMoveEvent, w: &mut Window, cx: &mut Cx<Self>) {
        let p = e.position;
        let x = f32::from(p.x);
        let y = f32::from(p.y);
        if w.is_window_active()
            && e.pressed_button.is_none()
            && self.ui.drag.is_none()
            && self.ui.panel.is_empty()
            && !self.modal
        {
            let top = MENUS.iter().any(|m| m.0 == self.ui.menu);
            if top || self.ui.menu.is_empty() {
                let target = self
                    .ui
                    .menu_buttons
                    .borrow()
                    .iter()
                    .position(|b| b.contains(&p));
                if let Some(i) = target {
                    self.ui.leave_menu = None;
                    if self.ui.menu != MENUS[i].0 {
                        self.show_menu(i);
                        cx.notify();
                    }
                    return;
                }
                if top {
                    if self.ui.menu_rect.get().is_some_and(|r| r.contains(&p)) {
                        self.ui.leave_menu = None;
                    } else {
                        self.ui.leave_menu.get_or_insert_with(Instant::now);
                    }
                }
            }
        }
        if self.ui.resizing {
            self.ratio = (x / width(w)).clamp(0.23, 0.77);
            self.dirty = true
        } else if let Some((k, left, len, min, max, step)) = self.ui.slider.clone() {
            let val = min + (((x - left) / len).clamp(0., 1.) * (max - min) / step).round() * step;
            self.configure(&k, json!((val * 100.).round() / 100.), w, cx)
        } else if let Some((_, start)) = self.ui.drag {
            if (p.x - start.x).abs() + (p.y - start.y).abs() < px(6.) {
                return;
            }
            self.ui.tear = x < 0. || x >= width(w) || !(0.0..115.).contains(&y);
            self.ui.target = (!self.ui.tear).then(|| {
                (self.ui.tab_start + ((x - 45.) / self.tab_width(w)) as usize)
                    .min(self.docs.len().saturating_sub(1))
            });
        } else {
            if self
                .ui
                .press
                .as_ref()
                .is_some_and(|(_, start)| (p.x - start.x).abs() + (p.y - start.y).abs() > px(4.))
            {
                self.ui.press = None
            }
            let link = if e.pressed_button.is_none() {
                self.link(p, cx)
            } else {
                None
            };
            if self.ui.preview.as_ref().map(|t| &t.0) == link.as_ref() {
                return;
            }
            self.ui.preview_shown = false;
            self.ui.preview = link.map(|l| (l, p, Instant::now()));
        }
        cx.notify()
    }
    fn up(&mut self, e: &MouseUpEvent, w: &mut Window, cx: &mut Cx<Self>) {
        if e.button != MouseButton::Left {
            return;
        }
        if let Some((id, start)) = self.ui.drag {
            let tear = self.ui.tear
                || e.position.x < px(0.)
                || e.position.x >= w.viewport_size().width
                || e.position.y < px(0.)
                || e.position.y > px(115.);
            if tear && (e.position.y - start.y).abs() + (e.position.x - start.x).abs() > px(6.) {
                if let Err(err) = self.detach(id, w, cx) {
                    self.toast(err.to_string())
                }
            } else if let (Some(i), Some(j)) = (self.index(id), self.ui.target)
                && j < self.docs.len()
            {
                let d = self.docs.remove(i);
                self.docs.insert(j, d);
                self.dirty = true
            }
        }
        if let Some((link, p)) = self.ui.press.take()
            && (p.x - e.position.x).abs() + (p.y - e.position.y).abs() < px(5.)
            && self.link(e.position, cx).as_ref() == Some(&link)
        {
            self.browse(link.url)
        }
        self.cancel_drag();
        cx.notify()
    }
    fn pane(&self, side: usize, id: usize, cx: &Cx<Self>) -> Div {
        let Some(i) = self.index(id) else {
            return div();
        };
        let d = &self.docs[i];
        let mirror = side == 1 && self.mirror.is_some();
        let ed = if mirror {
            self.mirror.as_ref().unwrap()
        } else {
            &d.editor
        };
        let mut body = col().size_full().min_w_0().min_h_0().overflow_hidden();
        if self.pair.is_some() {
            let title = if mirror {
                format!("{}  ·  同步只读", d.name)
            } else {
                d.name.clone()
            };
            body = body.child(
                row()
                    .h(px(32.))
                    .flex_shrink_0()
                    .px(px(8.))
                    .border_b_1()
                    .border_color(if side == self.side {
                        self.accent()
                    } else {
                        self.border()
                    })
                    .child(
                        self.button(&format!("pane:{side}"), cx)
                            .px(px(7.))
                            .child(
                                img(formats::tab_icon(&d.name))
                                    .size(px(17.))
                                    .flex_shrink_0(),
                            )
                            .child(line(title))
                            .max_w(relative(0.74))
                            .child(icon("chevron-down", 13.)),
                    )
                    .child(grow())
                    .when(side == 0 && !mirror && self.mirror.is_none(), |b| {
                        b.child(self.tool("swap", "", cx))
                    })
                    .child(self.tool(&format!("collapse:{side}"), "x", cx)),
            )
        }
        if let Some(stamp) = &d.external {
            let gone = stamp == "missing";
            body = body.child(
                row()
                    .h(px(37.))
                    .flex_shrink_0()
                    .px(px(10.))
                    .gap(px(6.))
                    .bg(rgba(0xe6a05635))
                    .child(
                        line(if gone {
                            "文件已移走或删除"
                        } else {
                            "磁盘上的文件已更改"
                        })
                        .flex_1(),
                    )
                    .child(
                        self.btn(
                            if gone { "saveAs" } else { "reload" },
                            if gone { "另存为" } else { "重新载入" },
                            cx,
                        )
                        .bg(self.over()),
                    )
                    .child(self.btn("keep", "保留当前", cx))
                    .capture_any_mouse_down(cx.listener(move |a, _, _, _| {
                        a.active = id;
                        a.side = side
                    })),
            )
        }
        let s = &self.settings;
        let dark = self.dark;
        let folds = s["folds"] == true;
        let wrap = s["wrap"] == true && s["wrapMarks"] == true;
        let f = gpui::FontFeatures::new([(
            gpui::FontFeatureTag::expect_valid(*b"gnsp"),
            (num(s, "spacing") * 10.).round() as u32,
        )]);
        let edit = Editor::new(ed)
            .gutter_style(
                gpui_component::input::GutterStyle::default()
                    .with_line_number_color(self.muted())
                    .with_line_number_font_size(px((num(s, "codeSize") - 1.).max(9.))),
            )
            .h(relative(1.))
            .w_full()
            .appearance(false)
            .bordered(false)
            .readonly(d.locked || mirror)
            .text_size(px(num(s, "codeSize").clamp(8., 18.)))
            .font_family(get(s, "codeFont").to_owned())
            .font_weight(FontWeight::NORMAL)
            .font_features(f)
            .line_height(relative(num(s, "lineHeight").clamp(1.2, 2.4)))
            .text_color(self.fg());
        let entity = ed.clone();
        let view = div()
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .pt(px(5.))
            .pr(px(if wrap { 17. } else { 4. }))
            .child(edit)
            .when(wrap || folds, |v| {
                v.child(
                    gpui::canvas(
                        |_, _, _| (),
                        move |bounds, _, w, cx| {
                            let e = entity.read(cx);
                            if folds {
                                gutter::paint(e, dark, w);
                            }
                            if !wrap {
                                return;
                            }
                            let Some(lh) = e.line_height() else { return };
                            let Some(range) = e.visible_row_range() else {
                                return;
                            };
                            let mut style = w.text_style();
                            style.color = rgba(0x8a969faa).into();
                            let mark = w.text_system().shape_line(
                                "↵".into(),
                                px(12.),
                                &[style.to_run("↵".len())],
                                None,
                            );
                            let map = e.display_map();
                            let len = map.display_row_count();
                            if len == 0 {
                                return;
                            }
                            let mut last = None;
                            let mut ys = vec![];
                            let first = map.buffer_line_to_display_row(range.start);
                            for r in (first..len).take(500) {
                                let row = map.display_row_to_buffer_line(r.min(len - 1));
                                if row >= range.end {
                                    break;
                                }
                                if last == Some(row) {
                                    continue;
                                }
                                last = Some(row);
                                if let Some(b) = e.row_bounds(row) {
                                    let mut y = b.top();
                                    if lh <= px(0.) {
                                        return;
                                    }
                                    if y < bounds.top() - lh {
                                        y += lh * ((bounds.top() - y) / lh).floor()
                                    }
                                    while y + lh * 1.5 < b.bottom() && y < bounds.bottom() {
                                        ys.push(y);
                                        y += lh
                                    }
                                }
                            }
                            for y in ys {
                                let _ = mark.paint(
                                    point(bounds.right() - px(16.), y),
                                    lh,
                                    gpui::TextAlign::Left,
                                    None,
                                    w,
                                    cx,
                                );
                            }
                        },
                    )
                    .absolute()
                    .size_full()
                    .top_0()
                    .left_0(),
                )
            });
        body.child(view)
    }
    fn workspace(&self, w: &Window, cx: &Cx<Self>) -> Div {
        if self.ui.home {
            return self.home(cx);
        }
        if let Some([l, r]) = self.pair {
            row()
                .size_full()
                .child(
                    div()
                        .h_full()
                        .w(px((width(w) - 5.) * self.ratio))
                        .child(self.pane(0, l, cx)),
                )
                .child(
                    div()
                        .w(px(5.))
                        .h_full()
                        .cursor_col_resize()
                        .bg(self.border())
                        .hover(|s| s.bg(rgb(0x5bb6a0)))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|a, e: &MouseDownEvent, _, cx| {
                                if e.click_count > 1 {
                                    a.ratio = 0.5;
                                    a.dirty = true
                                } else {
                                    a.ui.resizing = true
                                }
                                cx.notify()
                            }),
                        ),
                )
                .child(grow().h_full().child(self.pane(1, r, cx)))
        } else if self.docs.is_empty() {
            self.home(cx)
        } else {
            self.pane(0, self.active, cx)
        }
    }
    fn search_bar(&self, cx: &Cx<Self>) -> Div {
        let go = self.ui.search == "goto";
        let mut bar = row()
            .h(px(44.))
            .flex_shrink_0()
            .gap(px(5.))
            .px(px(12.))
            .bg(self.over())
            .child(if go { "跳转到行" } else { "查找" })
            .child(
                grow()
                    .max_w(px(340.))
                    .child(Input::new(&self.query).cleanable(true)),
            );
        if !go {
            if self.ui.search == "replace" {
                bar = bar
                    .child(grow().max_w(px(320.)).child(Input::new(&self.replacement)))
                    .child(self.btn("replaceNext", "替换", cx))
                    .child(self.btn("replaceAll", "全部替换", cx))
            }
            for (c, t, on) in [
                ("case", "Aa", self.ui.case),
                ("word", "全词", self.ui.word),
                ("regex", ".*", self.ui.regex),
            ] {
                bar = bar.child(
                    self.btn(c, t, cx)
                        .when(on, |b| b.bg(self.active_bg()).text_color(self.accent())),
                )
            }
            bar = bar
                .child(self.tool("prev", "arrow-up", cx))
                .child(self.tool("next", "arrow-down", cx))
        } else {
            bar = bar.child(self.btn("next", "跳转", cx))
        }
        bar.child(self.tool("searchClose", "x", cx))
    }
    fn preview(&self, l: &links::Link, p: Pt, w: &Window) -> Div {
        let m = self.ui.cache.get(&l.url).and_then(Option::as_ref);
        let title = m
            .map(|m| m.title.as_str())
            .filter(|t| !t.is_empty())
            .unwrap_or(&l.label);
        let desc = m.map(|m| m.description.as_str()).unwrap_or("");
        let x = f32::from(p.x).clamp(8., width(w) - 372.);
        let y = if f32::from(p.y) + 200. > height(w) {
            f32::from(p.y) - 189.
        } else {
            f32::from(p.y) + 22.
        };
        let mut card = col()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(360.))
            .max_h(px(178.))
            .overflow_hidden()
            .rounded(px(12.))
            .shadow_lg()
            .border_1()
            .border_color(if self.dark {
                rgba(0xffffff36)
            } else {
                rgba(0x17213530)
            })
            .bg(self.surface())
            .p(px(14.))
            .gap(px(7.))
            .text_size(px(12.))
            .child(
                row()
                    .gap(px(7.))
                    .text_color(self.accent())
                    .child(icon("globe", 15.))
                    .child(line(l.host.clone()).flex_1())
                    .child(icon("external-link", 14.)),
            );
        if !title.is_empty() {
            card = card.child(
                line(title.to_owned())
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
        }
        if !desc.is_empty() {
            card = card.child(
                div()
                    .line_height(px(18.))
                    .max_h(px(54.))
                    .overflow_hidden()
                    .child(desc.to_owned()),
            )
        }
        card.child(line(l.url.clone()).text_color(self.muted()))
    }
}

impl Note {
    fn checked(&self, cmd: &str) -> bool {
        match cmd {
            "lock" => self.doc().is_some_and(|d| d.locked),
            "split" => self.pair.is_some(),
            "mirror" => self.mirror.is_some(),
            "menuReg" => system::menu(None).unwrap_or(false),
            "formats" => formats::register(None).unwrap_or(false),
            _ => self.settings[cmd] == true,
        }
    }
    fn glass_surface(&self) -> Hsla {
        if self.settings["glass"] != true {
            return self.surface();
        }
        let mut tone: Hsla = rgb(if self.dark { 0x282c30 } else { 0xf9fafc }).into();
        tone.h = num(&self.settings, "hue") / 360.;
        tone.s = if self.dark { 0.065 } else { 0.14 };
        tone.a = if self.dark { 0.39 } else { 0.46 } + num(&self.settings, "wash") * 0.003;
        tone
    }
    // Sample this window before the panel text and controls enter the scene.
    fn popup_backdrop(&self, x: f32, y: f32, ww: f32, hh: f32, radius: f32) -> Div {
        let glass = self.settings["glass"] == true;
        let frost = num(&self.settings, "frost") / 100.;
        let bend = num(&self.settings, "refraction") / 100.;
        let dark = self.dark;
        rect(x, y, ww, hh).when(glass, |b| {
            b.child(
                gpui::canvas(
                    |_, _, _| (),
                    move |bounds, _, w, _| {
                        w.paint_quad(gpui_platform_windows::popup_glass(
                            bounds,
                            radius * w.scale_factor(),
                            frost,
                            bend,
                            dark,
                        ));
                    },
                )
                .size_full(),
            )
        })
    }
    fn menu(&self, w: &Window, cx: &Cx<Self>) -> Div {
        let key = self.ui.menu.as_str();
        let mut items = vec![];
        let doc = self.doc();
        let wide = matches!(key, "history" | "all" | "uiFont" | "codeFont");
        let ww = if wide { 340. } else { 263. };
        match key {
            "encoding" | "decode" | "choose" => {
                let op = match key {
                    "encoding" => "enc",
                    "decode" => "reload",
                    _ => "open",
                };
                for enc in document::ENCODINGS {
                    items.push((
                        format!("{op}:{enc}"),
                        enc.to_string(),
                        doc.is_some_and(|d| {
                            if key == "encoding" {
                                d.enc == *enc
                            } else {
                                d.meta["enc"] == *enc
                            }
                        }),
                    ))
                }
            }
            "eol" => {
                for s in ["CRLF", "LF", "CR"] {
                    items.push((
                        format!("lineEnd:{s}"),
                        s.into(),
                        doc.is_some_and(|d| d.eol == s),
                    ))
                }
            }
            "language" => {
                for &(lang, _, _) in syntax::LANG {
                    items.push((
                        format!("lang:{lang}"),
                        lang.into(),
                        doc.is_some_and(|d| d.lang == lang),
                    ))
                }
            }
            "history" => {
                for path in &self.hub.borrow().recent {
                    items.push((format!("recent:{path}"), base(path).to_owned(), false))
                }
                items.push(("clear".into(), "清空记录".into(), false))
            }
            "all" => {
                for d in &self.docs {
                    items.push((
                        format!("select:{}", d.id),
                        d.name.clone(),
                        self.active == d.id,
                    ))
                }
            }
            "tabSize" => {
                for n in [2, 4, 8] {
                    items.push((
                        format!("set:tabSize:{n}"),
                        format!("{n} 个空格"),
                        self.settings["tabSize"] == n,
                    ))
                }
            }
            "uiFont" | "codeFont" => {
                for n in &self.ui.fonts {
                    items.push((
                        format!("set:{key}:{n}"),
                        n.clone(),
                        self.settings[key] == *n,
                    ))
                }
            }
            _ => {
                let list = match key {
                    "tab" => "save saveAs copyPath - split detach - close others",
                    "context" => "undo redo - cut copy paste selectAll - find replace - wrap lock",
                    _ => MENUS.iter().find(|t| t.0 == key).map_or("", |v| v.2),
                };
                for cmd in list.split_whitespace() {
                    items.push((cmd.to_string(), label(cmd).0.to_string(), self.checked(cmd)))
                }
            }
        }
        if items.is_empty() {
            items.push(("none".into(), "暂无打开的文档".into(), false))
        }
        let hh = (items
            .iter()
            .map(|(c, _, _)| if c == "-" { 9. } else { 31. })
            .sum::<f32>()
            + 16.)
            .min(height(w) - 20.);
        let top = MENUS.iter().any(|m| m.0 == key);
        let hh = hh.min(height(w) - if top { 49. } else { 20. });
        let x = (self.ui.anchor[0] - if top { 0. } else { 12. }).clamp(8., width(w) - ww - 8.);
        let y = (if top { 38. } else { self.ui.anchor[1] + 5. }).clamp(8., height(w) - hh - 8.);
        self.ui
            .menu_rect
            .set(Some(Bounds::new(point(px(x), px(y)), size(px(ww), px(hh)))));
        let mut panel = rect(x, y, ww, hh)
            .id(SharedString::from(format!("list-{key}")))
            .occlude()
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .shadow_lg()
            .p(px(7.))
            .rounded(px(13.))
            .border_1()
            .border_color(if self.dark {
                rgba(0xffffff36)
            } else {
                rgba(0x17213530)
            })
            .bg(self.glass_surface());
        for (cmd, text, checked) in items {
            if cmd == "-" {
                panel = panel.child(div().flex_shrink_0().h(px(1.)).my(px(4.)).bg(self.border()));
                continue;
            }
            let (_, hot, glyph) = label(&cmd);
            let marker: AnyElement = if checked {
                icon("check", 15.).into_any_element()
            } else if wide && matches!(key, "history" | "all") {
                img(formats::tab_icon(&text))
                    .size(px(19.))
                    .into_any_element()
            } else if !glyph.is_empty() {
                icon(glyph, 15.).into_any_element()
            } else {
                gap(15.).into_any_element()
            };
            panel = panel.child(
                self.button(&cmd, cx)
                    .h(px(31.))
                    .px(px(9.))
                    .when(checked, |b| b.text_color(self.accent()))
                    .child(marker)
                    .child(line(text).flex_1())
                    .child(div().text_size(px(11.)).text_color(self.muted()).child(hot)),
            )
        }
        div()
            .absolute()
            .inset_0()
            .when(!top, |overlay| {
                overlay.child(
                    div()
                        .absolute()
                        .inset_0()
                        .occlude()
                        .on_any_mouse_down(cx.listener(|a, _, _, cx| {
                            a.ui.menu.clear();
                            cx.stop_propagation();
                            cx.notify()
                        })),
                )
            })
            .child(self.popup_backdrop(x, y, ww, hh, 13.))
            .child(panel)
    }
    fn toggle(&self, k: &str, t: &str, cx: &Cx<Self>) -> Stateful<Div> {
        let on = self.checked(k);
        self.button(k, cx)
            .w_full()
            .h(px(38.))
            .px(px(6.))
            .child(line(t.to_owned()))
            .child(grow())
            .child(
                row()
                    .rounded_full()
                    .w(px(34.))
                    .h(px(19.))
                    .px(px(3.))
                    .bg(if on {
                        rgb(0x248c76).into()
                    } else {
                        self.over()
                    })
                    .when(on, |s| s.justify_end())
                    .child(div().size(px(13.)).rounded_full().bg(if on {
                        rgb(0xffffff)
                    } else {
                        rgb(0x9a9fa6)
                    })),
            )
    }
    fn slider(
        &self,
        k: &'static str,
        t: &'static str,
        range: (f32, f32, f32),
        w: &Window,
        cx: &Cx<Self>,
    ) -> Div {
        let (min, max, step) = range;
        let val = num(&self.settings, k).clamp(min, max);
        let fraction = (val - min) / (max - min);
        let len = 204.;
        let left = width(w) - 36. - 52. - len;
        row()
            .w_full()
            .h(px(40.))
            .flex_shrink_0()
            .px(px(6.))
            .child(t)
            .child(grow())
            .child(
                row()
                    .w(px(len))
                    .h(px(24.))
                    .cursor_pointer()
                    .relative()
                    .child(
                        div()
                            .h(px(4.))
                            .rounded_full()
                            .w_full()
                            .bg(self.over())
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(fraction))
                                    .rounded_full()
                                    .bg(self.accent()),
                            ),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px((len - 14.) * fraction))
                            .rounded_full()
                            .size(px(14.))
                            .bg(self.accent()),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |a, e: &MouseDownEvent, w, cx| {
                            let start = left;
                            a.ui.slider = Some((k.into(), start, len, min, max, step));
                            let v = min
                                + (((f32::from(e.position.x) - start) / len).clamp(0., 1.)
                                    * (max - min)
                                    / step)
                                    .round()
                                    * step;
                            a.configure(k, json!((v * 100.).round() / 100.), w, cx)
                        }),
                    ),
            )
            .child(
                div()
                    .w(px(52.))
                    .text_right()
                    .text_color(self.accent())
                    .child(format!("{val}")),
            )
    }
    fn panel(&self, w: &Window, cx: &Cx<Self>) -> Div {
        let about = self.ui.panel == "about";
        let (ww, hh) = if about {
            (420., 352.)
        } else {
            (443., (height(w) - 72.).min(586.))
        };
        let x = if about {
            (width(w) - ww) / 2.
        } else {
            width(w) - ww - 12.
        };
        let y = if about { (height(w) - hh) / 2. } else { 48. };
        let mut panel = rect(x, y, ww, hh)
            .flex()
            .flex_col()
            .occlude()
            .rounded(px(15.))
            .shadow_lg()
            .border_1()
            .border_color(if self.dark {
                rgba(0xffffff36)
            } else {
                rgba(0x17213530)
            })
            .bg(self.glass_surface())
            .p(px(18.))
            .gap(px(15.))
            .child(
                row()
                    .gap(px(10.))
                    .child(icon(if about { "info" } else { "settings-2" }, 18.))
                    .child(
                        div()
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(if about { "关于 GlassNote" } else { "设置" }),
                    )
                    .child(grow())
                    .child(self.tool("dismiss", "x", cx)),
            );
        if about {
            panel = panel
                .child(
                    row()
                        .gap(px(14.))
                        .child(img("note.png").size(px(58.)))
                        .child(
                            col()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .text_size(px(23.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("GlassNote"),
                                )
                                .child(format!("版本 {}    ·    Windows x64", update::VERSION)),
                        ),
                )
                .child(
                    line("Rust   /   GPUI   /   rf-glass   /   Tree-sitter")
                        .text_color(self.muted()),
                )
                .child(self.toggle("autoUpdate", "启动时自动检查更新", cx))
                .child(line(self.ui.update.clone()).text_color(self.muted()))
                .child(grow())
                .child(
                    row()
                        .gap(px(7.))
                        .child(
                            self.btn("homepage", "项目主页", cx)
                                .child(icon("external-link", 14.)),
                        )
                        .child(grow())
                        .child(
                            self.btn(
                                if self.ui.available {
                                    "releases"
                                } else {
                                    "check"
                                },
                                if self.ui.available {
                                    "前往发布页"
                                } else {
                                    "检查更新"
                                },
                                cx,
                            )
                            .bg(self.over()),
                        ),
                )
        } else {
            let mut nav = row().gap(px(5.));
            for (i, t) in ["主题与玻璃", "字体与排版", "启动与系统"]
                .iter()
                .enumerate()
            {
                nav = nav.child(
                    self.btn(&format!("section:{i}"), *t, cx)
                        .flex_1()
                        .when(i == self.ui.section, |b| {
                            b.bg(self.over()).text_color(self.accent())
                        }),
                )
            }
            panel = panel.child(nav);
            let mut body = col()
                .id(("prefs", self.ui.section))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .gap(px(4.));
            match self.ui.section {
                0 => {
                    let mut themes = row()
                        .h(px(40.))
                        .px(px(6.))
                        .gap(px(4.))
                        .child("外观模式")
                        .child(grow());
                    for (k, t) in [("light", "浅色"), ("dark", "深色"), ("system", "跟随系统")]
                    {
                        themes = themes.child(
                            self.btn(&format!("set:theme:{k}"), t, cx)
                                .when(self.settings["theme"] == k, |b| {
                                    b.bg(self.over()).text_color(self.accent())
                                }),
                        )
                    }
                    body = body
                        .child(themes)
                        .child(self.toggle("glass", "玻璃渲染", cx))
                        .child(self.toggle("flatMaximized", "最大化时关闭边缘折射", cx));
                    for (k, t) in [
                        ("frost", "磨砂度"),
                        ("refraction", "折射度"),
                        ("saturation", "饱和度"),
                        ("tint", "染色强度"),
                        ("hue", "色调"),
                        ("wash", "界面遮罩"),
                    ] {
                        body = body.child(self.slider(
                            k,
                            t,
                            (0., if k == "hue" { 360. } else { 100. }, 1.),
                            w,
                            cx,
                        ))
                    }
                    let v = system::status(self.hwnd);
                    body = body.child(
                        line(format!(
                            "rf-glass    ·    {}    ·    {}",
                            get(&v, "state"),
                            get(&v, "mode")
                        ))
                        .text_color(self.muted())
                        .pt(px(13.)),
                    )
                }
                1 => {
                    for (font, t, k, title, max, min) in [
                        ("uiFont", "软件字体", "uiSize", "软件字号", 15., 10.),
                        ("codeFont", "代码字体", "codeSize", "代码字号", 18., 8.),
                    ] {
                        body = body
                            .child(
                                row().h(px(36.)).px(px(6.)).child(t).child(grow()).child(
                                    self.btn(font, get(&self.settings, font).to_string(), cx)
                                        .bg(self.over())
                                        .max_w(px(265.))
                                        .child(icon("chevron-down", 14.)),
                                ),
                            )
                            .child(self.slider(k, title, (min, max, 1.), w, cx))
                    }
                    body = body
                        .child(self.slider("lineHeight", "行间距", (1.2, 2.4, 0.1), w, cx))
                        .child(self.slider("spacing", "字间距", (0., 4., 0.1), w, cx))
                        .child(
                            row().px(px(6.)).child("缩进宽度").child(grow()).child(
                                self.btn(
                                    "tabSize",
                                    format!("{} 个空格", self.settings["tabSize"]),
                                    cx,
                                )
                                .child(icon("chevron-down", 14.)),
                            ),
                        );
                    for k in ["wrap", "wrapMarks", "lines", "folds"] {
                        body = body.child(self.toggle(k, label(k).0, cx))
                    }
                }
                _ => {
                    for (k, t) in [
                        ("restore", "启动时恢复上次会话"),
                        ("remember", "保留最近打开记录"),
                        ("autoUpdate", "自动检查更新"),
                        ("onlinePreview", "悬停时获取网页标题和摘要"),
                    ] {
                        body = body.child(self.toggle(k, t, cx))
                    }
                    body=body.child(div().px(px(6.)).text_color(self.muted()).text_size(px(11.)).child("悬停会向对应的公开网站请求页面信息。关闭后仅在本机显示链接地址。"))
                        .child(self.toggle("menuReg","右键菜单「用 GlassNote 打开」",cx))
                        .child(self.toggle("formats","注册文档类型与图标",cx))
                        .child(self.btn("defaults",format!("注册全部 {} 种格式并打开默认应用",formats::count()),cx).bg(self.over()).h(px(37.)))
                        .child(div().text_color(self.muted()).px(px(6.)).text_size(px(11.)).child("请在 Windows 设置中确认默认打开方式。"))
                }
            }
            panel = panel.child(body)
        }
        div()
            .absolute()
            .inset_0()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .occlude()
                    .bg(rgba(0x05060835))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|a, _, w, cx| a.action("dismiss", w, cx)),
                    ),
            )
            .child(self.popup_backdrop(x, y, ww, hh, 15.))
            .child(panel)
    }
}
impl Render for Note {
    fn render(&mut self, w: &mut Window, cx: &mut Cx<Self>) -> impl IntoElement {
        let title = self
            .doc()
            .filter(|_| !self.ui.home)
            .map(|d| {
                format!(
                    "{}{} — GlassNote",
                    if d.modified() { "● " } else { "" },
                    d.name
                )
            })
            .unwrap_or("GlassNote".into());
        if self.ui.title != title {
            w.set_window_title(&title);
            self.ui.title = title
        }
        self.ui.painted = Some(self.ui.live);
        let weak = cx.weak_entity();
        let mut root = col()
            .relative()
            .size_full()
            .overflow_hidden()
            .track_focus(&self.focus)
            .bg(self.bg())
            .text_color(self.fg())
            .font_family(get(&self.settings, "uiFont").to_owned())
            .text_size(px(dim(&self.settings)))
            .line_height(relative(1.45))
            .capture_key_down(cx.listener(Self::key))
            .capture_action(cx.listener(|a, _: &gpui_component::input::Search, w, cx| {
                cx.stop_propagation();
                a.action("find", w, cx)
            }))
            .capture_action(cx.listener(|a, _: &gpui_component::input::Replace, w, cx| {
                cx.stop_propagation();
                a.action("replace", w, cx)
            }))
            .capture_action(
                cx.listener(|a, event: &gpui_component::input::Enter, w, cx| {
                    use gpui::Focusable;
                    if a.ui.search.is_empty() {
                        return;
                    }
                    let replace = a.replacement.read(cx).focus_handle(cx).is_focused(w);
                    if replace || a.query.read(cx).focus_handle(cx).is_focused(w) {
                        cx.stop_propagation();
                        a.action(
                            if replace {
                                "replaceNext"
                            } else if event.shift {
                                "prev"
                            } else {
                                "next"
                            },
                            w,
                            cx,
                        )
                    }
                }),
            )
            .capture_action(cx.listener(|a, _: &gpui_component::input::Escape, w, cx| {
                if !a.ui.menu.is_empty() {
                    a.ui.menu.clear();
                    cx.stop_propagation();
                    cx.notify()
                } else if !a.ui.search.is_empty() {
                    cx.stop_propagation();
                    a.action("searchClose", w, cx)
                }
            }))
            .capture_any_mouse_down(cx.listener(Self::down))
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    move |_, _, w, _| {
                        let movement = weak.clone();
                        w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                            if phase == gpui::DispatchPhase::Capture {
                                let _ = movement.update(cx, |a, cx| a.motion(e, w, cx));
                            }
                        });
                        w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                            if phase == gpui::DispatchPhase::Capture {
                                let _ = weak.update(cx, |a, cx| a.up(e, w, cx));
                            }
                        });
                    },
                )
                .absolute()
                .size(px(1.)),
            )
            .on_scroll(cx.listener(|a, _, _, cx| {
                if a.ui.preview.take().is_some() {
                    cx.notify()
                }
            }))
            .on_drop(cx.listener(|a, p: &ExternalPaths, w, cx| {
                a.open(
                    p.paths()
                        .iter()
                        .map(|p| p.to_string_lossy().into_owned())
                        .collect(),
                    "",
                    w,
                    cx,
                );
                cx.notify()
            }))
            .child(self.title(w, cx))
            .child(self.strip(w, cx));
        if !self.ui.search.is_empty() {
            root = root.child(self.search_bar(cx))
        }
        root = root
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(self.workspace(w, cx)),
            )
            .child(self.status_bar(cx));
        if self.ui.tear {
            root = root.child(
                rect(width(w) / 2. - 90., 97., 180., 40.)
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(10.))
                    .bg(self.surface())
                    .child("松开以移至新窗口"),
            )
        }
        if !self.ui.panel.is_empty() {
            root = root.child(self.panel(w, cx))
        }
        if !self.ui.menu.is_empty() {
            root = root.child(self.menu(w, cx))
        }
        if let Some((l, p, t)) = &self.ui.preview {
            root = root.child(
                gpui::canvas(
                    |_, _, _| (),
                    |_, _, w, _| w.set_window_cursor_style(gpui::CursorStyle::PointingHand),
                )
                .absolute()
                .size(px(1.)),
            );
            if t.elapsed().as_millis() >= 300 {
                root = root.child(self.preview(l, *p, w))
            }
        }
        if let Some((msg, _)) = &self.ui.tip {
            root = root.child(
                line(msg.clone())
                    .absolute()
                    .bottom(px(40.))
                    .right(px(19.))
                    .max_w(relative(0.88))
                    .bg(self.surface())
                    .rounded(px(9.))
                    .shadow_lg()
                    .py(px(9.))
                    .px(px(16.))
                    .border_1()
                    .border_color(self.border()),
            )
        }
        root
    }
}
