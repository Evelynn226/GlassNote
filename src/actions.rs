use super::*;
use gpui::Focusable;
pub fn label(act: &str) -> (&'static str, &'static str, &'static str) {
    match act {
        "new" => ("新建文档", "Ctrl+N", "file-plus"),
        "open" => ("打开文件", "Ctrl+O", "folder-open"),
        "choose" => ("指定编码打开", "", "chevron-right"),
        "history" => ("最近打开", "", "clock"),
        "save" => ("保存", "Ctrl+S", "save"),
        "saveAs" => ("另存为", "Ctrl+Shift+S", ""),
        "saveAll" => ("全部保存", "Ctrl+Alt+S", "save-all"),
        "reload" => ("从磁盘重新载入", "F5", ""),
        "copyPath" => ("复制完整路径", "", ""),
        "close" => ("关闭标签", "Ctrl+W", "x"),
        "others" => ("关闭其他标签", "", ""),
        "detach" => ("移至新窗口", "", "external-link"),
        "split" => ("左右分栏", "Ctrl+\\", "columns-2"),
        "mirror" => ("同一文档对照阅读", "", "book-open"),
        "swap" => ("交换左右栏", "", "arrow-left-right"),
        "exit" => ("退出", "Alt+F4", ""),
        "undo" => ("撤销", "Ctrl+Z", "undo-2"),
        "redo" => ("重做", "Ctrl+Y", "redo-2"),
        "cut" => ("剪切", "Ctrl+X", ""),
        "copy" => ("复制", "Ctrl+C", ""),
        "paste" => ("粘贴", "Ctrl+V", ""),
        "selectAll" => ("全选", "Ctrl+A", ""),
        "blank" => ("清除空行", "", ""),
        "trim" => ("清除行尾空白", "", ""),
        "dedup" => ("删除重复行", "", ""),
        "find" => ("查找", "Ctrl+F", "search"),
        "replace" => ("查找和替换", "Ctrl+H", "replace"),
        "goto" => ("跳转到行", "Ctrl+G", ""),
        "lock" => ("只读模式", "", "lock-keyhole"),
        "wrap" => ("自动换行", "Alt+Z", "text-wrap"),
        "lines" => ("显示行号", "", ""),
        "folds" => ("显示折叠栏", "", ""),
        "wrapMarks" => ("显示自动换行符", "", ""),
        "toggleFold" => ("折叠 / 展开当前块", "Ctrl+Shift+F", ""),
        "foldAll" => ("全部折叠", "Ctrl+Alt+[", ""),
        "unfoldAll" => ("全部展开", "Ctrl+Alt+]", ""),
        "zoomIn" => ("放大代码字号", "Ctrl++", ""),
        "zoomOut" => ("缩小代码字号", "Ctrl+−", ""),
        "zoomReset" => ("重置代码字号", "Ctrl+0", ""),
        "encoding" => ("文本编码", "", ""),
        "decode" => ("以其他编码重新读取", "", ""),
        "language" => ("语法高亮", "", ""),
        "eol" => ("换行符", "", ""),
        "theme" => ("切换深浅色模式", "", "moon"),
        "settings" => ("设置", "Ctrl+,", "settings-2"),
        "about" => ("关于 GlassNote", "", "info"),
        "check" => ("检查更新", "", "cloud"),
        "homepage" => ("项目主页", "", "external-link"),
        "home" => ("起始页", "", "house"),
        "clear" => ("清空记录", "", ""),
        "min" => ("最小化", "", "minus"),
        "max" => ("最大化 / 还原", "", "square"),
        "quit" => ("关闭窗口", "", "x"),
        "all" => ("所有标签", "", "chevron-down"),
        _ => ("", "", ""),
    }
}

use gpui_component::input;
use regex::RegexBuilder;
pub const MENUS: &[(&str, &str, &str)] = &[
    (
        "file",
        "文件",
        "new open choose history - save saveAs saveAll reload copyPath - close others exit",
    ),
    (
        "edit",
        "编辑",
        "undo redo - cut copy paste selectAll - blank trim dedup",
    ),
    ("search", "搜索", "find replace goto"),
    (
        "view",
        "视图",
        "split mirror swap detach - wrap wrapMarks lines folds toggleFold foldAll unfoldAll lock - zoomIn zoomOut zoomReset - theme settings",
    ),
    ("format", "格式", "encoding decode eol language"),
    ("help", "帮助", "homepage check about"),
];

fn cleanup(text: &str, op: &str) -> String {
    let mut seen = std::collections::HashSet::new();
    text.split('\n')
        .filter_map(|line| match op {
            "trim" => Some(line.trim_end()),
            "blank" => (!line.trim().is_empty()).then_some(line),
            _ => seen.insert(line).then_some(line),
        })
        .collect::<Vec<_>>()
        .join("\n")
}
impl Note {
    pub fn action(&mut self, cmd: &str, w: &mut Window, cx: &mut Cx<Self>) {
        if let Err(e) = self.run_action(cmd, w, cx) {
            self.toast(format!("{e:#}"))
        }
        cx.notify()
    }
    fn run_action(&mut self, cmd: &str, w: &mut Window, cx: &mut Cx<Self>) -> Result<()> {
        if self.modal {
            return Ok(());
        }
        let (act, arg) = cmd.split_once(':').unwrap_or((cmd, ""));
        let id = self.active;
        let n = arg.parse::<usize>().unwrap_or_default();
        let prev = std::mem::take(&mut self.ui.menu);
        self.ui.leave_menu = None;
        self.ui.preview = None;
        let s = &self.settings;
        if self.ui.home
            && matches!(
                act,
                "save"
                    | "saveAs"
                    | "reload"
                    | "copyPath"
                    | "others"
                    | "detach"
                    | "undo"
                    | "redo"
                    | "cut"
                    | "copy"
                    | "paste"
                    | "selectAll"
                    | "blank"
                    | "trim"
                    | "dedup"
                    | "find"
                    | "replace"
                    | "goto"
                    | "lock"
                    | "encoding"
                    | "decode"
                    | "eol"
                    | "language"
                    | "foldAll"
                    | "unfoldAll"
                    | "toggleFold"
            )
        {
            return Ok(());
        }
        match act {
            "close" if self.ui.home && n == 0 => {
                self.ui.home = false;
                self.focus_doc(w, cx)
            }
            "home" => {
                self.ui.home = !self.ui.home && !self.docs.is_empty();
                self.ui.search.clear();
                self.ui.press = None;
                self.focus_doc(w, cx)
            }
            "menu" => {
                if let Some(index) = MENUS.iter().position(|m| m.0 == arg) {
                    self.show_menu(index);
                }
            }
            "choose" | "history" | "encoding" | "language" | "decode" | "eol" | "all"
            | "uiFont" | "codeFont" | "tabSize" => {
                self.ui.menu = act.into();
                if prev.is_empty() {
                    let p = w.mouse_position();
                    self.ui.anchor = [p.x.into(), p.y.into()]
                }
                if act.ends_with("Font") && self.ui.fonts.is_empty() {
                    self.ui.fonts = system::fonts().into_iter().collect()
                }
            }
            "settings" | "about" => {
                self.ui.panel = if self.ui.panel == act {
                    String::new()
                } else {
                    act.into()
                };
                self.ui.search.clear();
                if self.ui.panel.is_empty() {
                    self.focus_doc(w, cx)
                } else {
                    w.focus(&self.focus, cx)
                }
            }
            "section" => self.ui.section = n,
            "dismiss" => {
                self.ui.panel.clear();
                self.focus_doc(w, cx)
            }
            "homepage" | "releases" => {
                self.browse(update::homepage(act == "releases"));
            }
            "check" => {
                self.check(false);
                self.ui.panel = "about".into();
                w.focus(&self.focus, cx)
            }
            "menuReg" => {
                system::menu(Some(!system::menu(None)?))?;
            }
            "formats" => {
                formats::register(Some(!formats::register(None)?))?;
            }
            "defaults" => {
                let r = formats::defaults()?;
                self.toast(if r["opened"] == true {
                    "请在 Windows 设置中确认默认应用"
                } else {
                    "已注册，请在系统默认应用中选择 GlassNote"
                })
            }
            "clear" => {
                self.hub.borrow_mut().recent.clear();
                self.dirty = true
            }
            "set" => {
                if let Some((k, v)) = arg.split_once(':') {
                    self.configure(
                        k,
                        if k == "tabSize" {
                            json!(v.parse::<usize>()?)
                        } else {
                            json!(v)
                        },
                        w,
                        cx,
                    )
                }
            }
            "theme" => self.configure(
                "theme",
                json!(if self.dark { "light" } else { "dark" }),
                w,
                cx,
            ),
            "remember" | "restore" | "wrap" | "wrapMarks" | "folds" | "lines" | "glass"
            | "flatMaximized" | "onlinePreview" | "autoUpdate" => {
                self.configure(act, json!(s[act] != true), w, cx)
            }
            "zoomIn" | "zoomOut" | "zoomReset" => {
                let size = num(s, "codeSize");
                self.configure(
                    "codeSize",
                    json!(
                        match act {
                            "zoomIn" => size + 1.,
                            "zoomOut" => size - 1.,
                            _ => num(&defaults(), "codeSize"),
                        }
                        .clamp(8., 18.)
                    ),
                    w,
                    cx,
                )
            }
            "min" => w.minimize_window(),
            "max" => w.zoom_window(),
            "exit" | "quit" => {
                let mut ops = self
                    .docs
                    .iter()
                    .map(|d| Op::Check(d.id))
                    .collect::<Vec<_>>();
                ops.push(Op::Exit);
                self.start(ops, w, cx)
            }
            "new" => self.new_doc(w, cx),
            "open" => self.start([Op::Pick(arg.into())], w, cx),
            "recent" => self.open(vec![arg.into()], "", w, cx),
            "select" => self.select(n, w, cx),
            "close" => {
                let j = if n == 0 { id } else { n };
                self.start([Op::Check(j), Op::Remove(j)], w, cx)
            }
            "others" => {
                let ops = self
                    .docs
                    .iter()
                    .filter(|d| d.id != id)
                    .flat_map(|d| [Op::Check(d.id), Op::Remove(d.id)])
                    .collect::<Vec<_>>();
                self.start(ops, w, cx)
            }
            "nextTab" | "prevTab" => {
                if let Some(i) = self.index(id) {
                    let l = self.docs.len();
                    let j = if act == "nextTab" {
                        (i + 1) % l
                    } else {
                        (i + l - 1) % l
                    };
                    self.select(self.docs[j].id, w, cx)
                }
            }
            "tabLeft" => self.ui.tab_start = self.ui.tab_start.saturating_sub(1),
            "tabRight" => {
                self.ui.tab_start =
                    (self.ui.tab_start + 1).min(self.docs.len().saturating_sub(self.capacity(w)))
            }
            "save" | "saveAs" => self.start([Op::Save(id, act == "saveAs")], w, cx),
            "saveAll" => {
                let ops = self
                    .docs
                    .iter()
                    .filter(|d| d.modified())
                    .map(|d| Op::Save(d.id, false))
                    .collect::<Vec<_>>();
                self.start(ops, w, cx)
            }
            "reload" => self.start([Op::Reload(id, arg.into(), false)], w, cx),
            "keep" => {
                if let Some(i) = self.index(id) {
                    self.docs[i].seen = self.docs[i].external.take()
                }
            }
            "copyPath" => {
                if let Some(d) = self.doc() {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(d.path.clone()))
                }
            }
            "split" | "mirror" => {
                self.ui.home = false;
                self.split(act == "mirror", w, cx)
            }
            "swap" => {
                if self.mirror.is_none()
                    && let Some(p) = &mut self.pair
                {
                    p.swap(0, 1);
                    self.side = 1 - self.side;
                    self.dirty = true
                }
            }
            "pane" => {
                if let Some(p) = self.pair {
                    self.side = n;
                    self.active = p[n];
                    self.ui.menu = "all".into();
                    self.ui.anchor = [w.mouse_position().x.into(), 106.]
                }
            }
            "collapse" => {
                if let Some(p) = self.pair {
                    self.active = p[1 - n];
                    self.split(false, w, cx)
                }
            }
            "detach" => self.detach(id, w, cx)?,
            "find" | "replace" | "goto" if self.doc().is_some() => {
                let e = self.doc().unwrap().editor.read(cx);
                let text = if act == "goto" {
                    String::new()
                } else if !e.selected_range().is_empty() && e.selected_range().len() < 512 {
                    e.selected_value().to_string()
                } else {
                    self.query.read(cx).value().to_string()
                };
                self.ui.search = act.into();
                self.query.update(cx, |q, c| {
                    q.set_value(text, w, c);
                    q.focus(w, c);
                    q.select_all(w, c)
                })
            }
            "case" => self.ui.case = !self.ui.case,
            "word" => self.ui.word = !self.ui.word,
            "regex" => self.ui.regex = !self.ui.regex,
            "searchClose" => {
                self.ui.search.clear();
                self.focus_doc(w, cx)
            }
            "next" | "prev" | "replaceNext" | "replaceAll" => self.find(act, w, cx)?,
            _ => {
                let Some(i) = self.index(id) else {
                    return Ok(());
                };
                let d = &mut self.docs[i];
                let ed = d.editor.clone();
                match act {
                    "lock" => d.locked = !d.locked,
                    "enc" => d.enc = arg.into(),
                    "lineEnd" => d.eol = arg.into(),
                    "lang" => {
                        d.lang = arg.into();
                        for item in std::iter::once(&ed).chain(self.mirror.iter()) {
                            item.update(cx, |e, c| e.set_highlighter(syntax::key(arg), c))
                        }
                    }
                    "blank" | "trim" | "dedup" if !d.locked => {
                        let v = cleanup(&ed.read(cx).value(), act);
                        ed.update(cx, |e, c| {
                            e.select_all(w, c);
                            e.replace(v, w, c)
                        })
                    }
                    "toggleFold" | "foldAll" | "unfoldAll" => ed.update(cx, |e, c| match act {
                        "foldAll" => e.fold_all(c),
                        "unfoldAll" => e.unfold_all(c),
                        _ => {
                            let row = e.cursor_position().line as usize;
                            if let Some(f) = e
                                .fold_candidates()
                                .iter()
                                .rev()
                                .find(|f| f.start_line <= row && row <= f.end_line)
                            {
                                e.set_folded(
                                    f.start_line,
                                    !e.display_map().is_folded_at(f.start_line),
                                    c,
                                );
                            }
                        }
                    }),
                    _ => {
                        let action: Box<dyn gpui::Action> = match act {
                            "undo" => Box::new(input::Undo),
                            "redo" => Box::new(input::Redo),
                            "cut" => Box::new(input::Cut),
                            "copy" => Box::new(input::Copy),
                            "paste" => Box::new(input::Paste),
                            "selectAll" => Box::new(input::SelectAll),
                            _ => return Ok(()),
                        };
                        self.focus_doc(w, cx);
                        w.dispatch_action(action, cx)
                    }
                }
                self.dirty = true
            }
        }
        Ok(())
    }
    fn find(&mut self, op: &str, w: &mut Window, cx: &mut Cx<Self>) -> Result<()> {
        let Some(d) = self.doc() else { return Ok(()) };
        let ed = d.editor.clone();
        let q = self.query.read(cx).value();
        if self.ui.search == "goto" {
            let line = q.trim().parse::<usize>().unwrap_or(0);
            anyhow::ensure!(
                line > 0 && line <= ed.read(cx).text().lines_len(),
                "请输入有效行号"
            );
            ed.update(cx, |e, c| {
                e.set_cursor_position(input::Position::new(line as u32 - 1, 0), w, c)
            });
            self.ui.search.clear();
            return Ok(());
        }
        anyhow::ensure!(!q.is_empty(), "请输入查找内容");
        let mut pattern = if self.ui.regex {
            q.to_string()
        } else {
            regex::escape(&q)
        };
        if self.ui.word {
            pattern = format!(r"\b(?:{pattern})\b")
        }
        let re = RegexBuilder::new(&pattern)
            .case_insensitive(!self.ui.case)
            .multi_line(true)
            .build()?;
        let text = ed.read(cx).value();
        let selected = ed.read(cx).selected_range();
        let sub = self.replacement.read(cx).value();
        let replacement = if self.ui.regex {
            sub.to_string()
        } else {
            sub.replace('$', "$$")
        };
        if op.starts_with("replace") {
            anyhow::ensure!(!d.locked, "当前为只读模式");
            if op == "replaceAll" {
                let mut result = String::new();
                let mut end = 0;
                let mut count = 0;
                for cap in re.captures_iter(&text) {
                    let mat = cap.get(0).unwrap();
                    result.push_str(&text[end..mat.start()]);
                    cap.expand(&replacement, &mut result);
                    anyhow::ensure!(result.len() <= document::LIMIT as usize * 4, "替换结果过大");
                    end = mat.end();
                    count += 1;
                }
                result.push_str(&text[end..]);
                if count > 0 {
                    ed.update(cx, |e, c| {
                        e.select_all(w, c);
                        e.replace(result, w, c)
                    })
                }
                self.toast(format!("已替换 {count} 处"));
                return Ok(());
            }
            if let Some(caps) = re.captures_at(&text, selected.start)
                && caps.get(0).unwrap().range() == selected
            {
                let mut v = String::new();
                caps.expand(&replacement, &mut v);
                ed.update(cx, |e, c| e.replace(v, w, c));
                return self.find("next", w, cx);
            }
        }
        let next = if op == "prev" {
            re.find_iter(&text)
                .take_while(|m| m.start() < selected.start)
                .last()
                .or_else(|| re.find_iter(&text).last())
        } else {
            re.find_at(&text, selected.end).or_else(|| re.find(&text))
        };
        if let Some(m) = next {
            ed.update(cx, |e, c| e.set_selected_range(m.range(), c))
        } else {
            self.toast("未找到匹配项")
        }
        Ok(())
    }
    pub fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Cx<Self>) {
        let k = &e.keystroke;
        let m = k.modifiers;
        let name = k.key.as_str();
        let cmd = if name == "escape" {
            self.cancel_drag();
            self.ui.preview = None;
            if !self.ui.menu.is_empty() {
                self.ui.menu.clear();
                cx.notify();
                return;
            }
            if !self.ui.panel.is_empty() {
                "dismiss"
            } else if !self.ui.search.is_empty() {
                "searchClose"
            } else if self.ui.home {
                "home"
            } else {
                return;
            }
        } else if !self.ui.panel.is_empty() {
            if m.control && name == "," {
                "dismiss"
            } else {
                return;
            }
        } else if m.control {
            match name {
                "n" => "new",
                "o" => "open",
                "s" if m.shift => "saveAs",
                "s" if m.alt => "saveAll",
                "s" => "save",
                "w" => "close",
                "tab" if m.shift => "prevTab",
                "tab" => "nextTab",
                "f" if m.shift => "toggleFold",
                "f" => "find",
                "h" => "replace",
                "g" => "goto",
                "0" => "zoomReset",
                "=" | "+" => "zoomIn",
                "-" => "zoomOut",
                "," => "settings",
                "\\" => "split",
                "[" if m.alt => "foldAll",
                "]" if m.alt => "unfoldAll",
                _ => return,
            }
        } else if name == "z" && m.alt {
            "wrap"
        } else if name == "f5" {
            "reload"
        } else if !self.ui.search.is_empty()
            && name == "enter"
            && (self.query.read(cx).focus_handle(cx).is_focused(w)
                || self.replacement.read(cx).focus_handle(cx).is_focused(w))
        {
            if self.replacement.read(cx).focus_handle(cx).is_focused(w) {
                "replaceNext"
            } else if m.shift {
                "prev"
            } else {
                "next"
            }
        } else {
            return;
        };
        cx.stop_propagation();
        w.prevent_default();
        self.action(cmd, w, cx);
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        assert_eq!(cleanup("甲\n\n \n乙", "blank"), "甲\n乙");
        assert_eq!(cleanup("甲\n甲\n乙", "dedup"), "甲\n乙");
        assert_eq!(cleanup("甲 \n乙\t", "trim"), "甲\n乙")
    }
}
