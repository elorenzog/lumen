mod editor;
mod guide;
mod settings;
use super::*;
pub(crate) use editor::Editor;
thread_local! {static DARK: std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
#[derive(Default)]
pub(super) struct LibraryFilter {
    query: String,
    focused: bool,
    testament: usize,
    list: bool,
}
impl LibraryFilter {
    pub(super) fn blur(&mut self) {
        self.focused = false;
        self.query.clear();
    }
    fn accepts(&self, n: u8) -> bool {
        (self.testament == 0 || self.testament == if n <= 39 { 1 } else { 2 })
            && fold(book(n)).contains(&fold(self.query.trim()))
    }
}
const RAIL: u32 = 0xeef0f4;
const BUTTON: u32 = 0xf4f6f9;
const HOVER: u32 = 0xe8ebf0;
const EDGE: u32 = 0xcbd1da;
const BG: u32 = 0xf7f8fa;
const WHITE: u32 = 0xffffff;
const INK: u32 = 0x191c21;
const MUTED: u32 = 0x485360;
const LINE: u32 = 0xe1e5ea;
const BLUE: u32 = 0x3a4d8f;
const SOFT: u32 = 0xe7eaf6;
const GOLD: u32 = 0x8a6410;
fn tone(c: u32) -> Rgba {
    rgb(if DARK.get() {
        match c {
            RAIL => 0x0f1216,
            BG => 0x14171c,
            WHITE => 0x1c2027,
            BUTTON => 0x23272f,
            HOVER | 0xe9eaf0 | 0xf0f3f9 => 0x2b3038,
            EDGE => 0x3e4552,
            INK => 0xeef1f5,
            MUTED => 0xbec8d5,
            LINE => 0x2c313a,
            BLUE => 0xb4c5ff,
            SOFT => 0x1f2742,
            GOLD => 0xd5a34a,
            0x247556 => 0x6fa982,
            0xb64141 => 0xe88b78,
            0xd4dff9 | 0xdce6fc => 0x2a3558,
            _ => c,
        }
    } else {
        c
    })
}
struct NavTip(&'static str);
impl Render for NavTip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        card().p_2().text_color(tone(INK)).child(self.0)
    }
}
fn row() -> Div {
    div().flex().items_center().gap_2()
}
fn col() -> Div {
    div().flex().flex_col().gap_3()
}
fn card() -> Div {
    col()
        .p_4()
        .rounded_lg()
        .bg(tone(WHITE))
        .border_1()
        .border_color(tone(LINE))
}
fn caption(s: impl Into<SharedString>) -> Div {
    div()
        .text_size(rems(0.84))
        .text_color(tone(MUTED))
        .child(s.into())
}
fn heading(s: impl Into<SharedString>) -> Div {
    div()
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(25.))
        .line_height(px(33.))
        .child(s.into())
}
fn icon(c: char) -> Div {
    div()
        .font_family("Segoe MDL2 Assets")
        .text_size(rems(1.13))
        .child(c.to_string())
}
fn program_count(n: usize) -> String {
    if n == 1 {
        "1 elemento".into()
    } else {
        format!("{n} elementos")
    }
}
fn clock(ms: i64) -> String {
    format!("{}:{:02}", ms / 60000, ms / 1000 % 60)
}
fn btn(
    cx: &Context<Desk>,
    label: impl Into<SharedString>,
    active: bool,
    action: impl Fn(&mut Desk, &mut Context<Desk>) + 'static,
) -> Stateful<Div> {
    let label = label.into();
    row()
        .id(label.clone())
        .justify_center()
        .flex_none()
        .rounded_md()
        .px_2()
        .py_1p5()
        .text_sm()
        .whitespace_nowrap()
        .cursor_pointer()
        .bg(tone(if active { SOFT } else { BUTTON }))
        .border_1()
        .border_color(tone(if active { BLUE } else { EDGE }))
        .text_color(tone(if active { BLUE } else { INK }))
        .hover(|s| s.bg(tone(0xdce6fc)).text_color(tone(BLUE)))
        .on_click(cx.listener(move |d, _, _, cx| {
            action(d, cx);
            cx.notify()
        }))
        .child(label)
}
fn action(
    cx: &Context<Desk>,
    glyph: char,
    label: &'static str,
    active: bool,
    f: impl Fn(&mut Desk, &mut Context<Desk>) + 'static,
) -> Stateful<Div> {
    btn(cx, label, active, f).child(icon(glyph))
}
fn tool_button(
    cx: &Context<Desk>,
    label: &'static str,
    active: bool,
    action: impl Fn(&mut Desk, &mut Context<Desk>) + 'static,
) -> Stateful<Div> {
    row()
        .id(label)
        .size(rems(2.2))
        .flex_none()
        .justify_center()
        .rounded_md()
        .cursor_pointer()
        .when(active, |s| s.bg(tone(SOFT)))
        .text_color(tone(if active { BLUE } else { INK }))
        .hover(|s| s.bg(tone(0xdce6fc)).text_color(tone(BLUE)))
        .tooltip(move |_, cx| cx.new(move |_| NavTip(label)).into())
        .on_click(cx.listener(move |d, _, _, cx| {
            action(d, cx);
            cx.notify()
        }))
}
fn tool(
    cx: &Context<Desk>,
    glyph: char,
    label: &'static str,
    active: bool,
    action: impl Fn(&mut Desk, &mut Context<Desk>) + 'static,
) -> Stateful<Div> {
    tool_button(cx, label, active, action).child(icon(glyph))
}

#[derive(Clone, Copy)]
pub(super) struct Scrub {
    bounds: Bounds<Pixels>,
    volume: bool,
    fraction: f32,
}
impl Scrub {
    fn at(self, x: Pixels) -> f32 {
        ((x - self.bounds.origin.x) / self.bounds.size.width.max(px(1.))).clamp(0., 1.)
    }
}
fn primary(b: Stateful<Div>) -> Stateful<Div> {
    b.bg(rgb(if DARK.get() { 0x33468a } else { BLUE }))
        .border_color(rgb(if DARK.get() { 0x33468a } else { BLUE }))
        .text_color(gpui::rgb(WHITE))
        .font_weight(FontWeight::SEMIBOLD)
        .hover(|s| s.bg(tone(0x264c9f)).text_color(gpui::rgb(WHITE)))
}
impl Desk {
    fn select_folder(&mut self, cx: &mut Context<Self>) {
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Carpeta del Himnario Adventista 2009".into()),
        });
        cx.spawn(async move |this,cx|{
            let Ok(Ok(Some(paths)))=prompt.await else{return};
            let Some(dir)=paths.into_iter().next() else{return};
            let (songs,linked,result)=cx.background_executor().spawn(async move {
                let songs=hymns(&dir,&root().join("resources/local-media"));
                let linked=songs.iter().filter(|s|s.path.is_some()).count();
                let config=media_config();
                let result=if linked>0{
                    std::fs::create_dir_all(config.parent().unwrap())
                       .and_then(|_|std::fs::write(config,dir.to_string_lossy().as_bytes()))
                }else{Ok(())};
                (songs,linked,result)
            }).await;
            let _=this.update(cx,|d,cx|{
                if linked==0{
                    d.status="No encontré MKV numerados del 001 al 613. Se conserva la carpeta anterior.".into();
                }else{
                    d.set_songs(songs);
                    d.status=if result.is_err(){"No se pudo guardar la carpeta".into()}else{format!("{linked} videos vinculados")};
                }
                cx.notify();
            });
        }).detach();
    }
    pub fn move_by(&mut self, n: isize) {
        let p = match self.pick() {
            Pick::Song(i) => Pick::Song(
                i.saturating_add_signed(n)
                    .min(self.songs.len().saturating_sub(1)),
            ),
            Pick::Text(b, i, span) => {
                let Some(t) = self.bibles.get(b) else { return };
                Pick::Text(
                    b,
                    i.saturating_add_signed(if n > 0 { span as isize } else { n })
                        .min(t.verses.len() - 1),
                    1,
                )
            }
        };
        self.choose(p)
    }

    fn select(&mut self, p: Pick, cx: &mut Context<Self>) {
        self.choose(p);
        if self.automatic {
            self.project(cx)
        }
    }
    fn navigate(&mut self, dir: isize, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.editor {
            e.browse(&self.bibles, dir);
            return;
        }
        self.move_by(dir);
        if self.automatic {
            self.project(cx)
        }
    }
    fn add(&mut self) {
        if self.entry(self.pick()).is_some() {
            self.queue.push(self.pick());
            self.added.push(stamp());
            self.status = format!("Añadido al programa · {}", program_count(self.queue.len()))
        }
    }
    pub fn pause(&mut self) {
        if self.player.is_some() {
            self.paused = !self.paused;
            self.send(Control::Pause(self.paused))
        }
    }
    pub fn volume_by(&mut self, n: i32) {
        self.volume = (self.volume + n).clamp(0, 100);
        self.send(Control::Volume(self.volume))
    }
    fn result(&self, i: usize) -> Pick {
        if self.music {
            Pick::Song(i)
        } else {
            Pick::Text(self.bible, i, 1)
        }
    }
    fn key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        if self.editor.is_some() {
            self.editor_key(k, cx);
            return;
        }
        if k.modifiers.alt {
            return;
        }
        if self.library_filter.focused && self.section == 0 && !self.music {
            match k.key.as_str() {
                "escape" => self.library_filter.blur(),
                "backspace" => {
                    self.library_filter.query.pop();
                }
                "enter" => {
                    if let Some((_, &i)) = self.bibles.get(self.bible).and_then(|b| {
                        b.chapters
                            .iter()
                            .find(|((n, _), _)| self.library_filter.accepts(*n))
                    }) {
                        self.choose(Pick::Text(self.bible, i, 1))
                    }
                }
                "v" if k.modifiers.control => {
                    if let Some(s) = cx.read_from_clipboard().and_then(|x| x.text()) {
                        self.library_filter.query = s.trim().chars().take(36).collect();
                    }
                }
                _ => {
                    let c = if k.key == "space" {
                        " "
                    } else {
                        k.key_char.as_deref().unwrap_or(&k.key)
                    };
                    if !k.modifiers.control && c.chars().count() == 1 {
                        if self.library_filter.query.len() < 72 {
                            self.library_filter.query.push_str(c)
                        }
                    } else {
                        self.library_filter.blur();
                        self.key(e, window, cx);
                        return;
                    }
                }
            }
            cx.notify();
            return;
        }
        if k.modifiers.control {
            match k.key.as_str() {
                "e" => self.edit_style(cx),
                "+" | "=" | "-" | "0" => {
                    self.prefs.zoom = match k.key.as_str() {
                        "0" => 0,
                        "-" => (self.prefs.zoom - 1).max(-2),
                        _ => (self.prefs.zoom + 1).min(3),
                    };
                    self.save()
                }
                "l" => {
                    self.section = 0;
                    self.choose(self.pick())
                }
                "v" => {
                    if let Some(s) = cx.read_from_clipboard().and_then(|x| x.text()) {
                        self.section = 0;
                        self.query = s.trim().chars().take(100).collect();
                        self.filter()
                    }
                }
                "z" if self.editor.is_none() => self.undo_remove(),
                "d" => self.favorite(self.pick()),
                "enter" => self.add(),
                _ => return,
            }
        } else {
            match k.key.as_str() {
                "escape" => {
                    if self.selector != 0 || !self.query.is_empty() {
                        self.choose(self.pick())
                    } else if self.section != 0 {
                        self.section = 0
                    } else {
                        self.stop(cx)
                    }
                }
                "f5" => self.project(cx),
                "f6" => self.curtain(true, cx),
                "f7" => self.curtain(false, cx),
                "f8" => self.stop(cx),
                "up" | "down" => self.navigate(if k.key == "up" { -1 } else { 1 }, cx),
                "enter" => {
                    if self.query.is_empty() {
                        self.project(cx)
                    } else if let Some((i, n)) = self.range_hit() {
                        self.select(Pick::Text(self.bible, i, n), cx)
                    } else if let Some(&i) = self.hits.first() {
                        self.select(self.result(i), cx)
                    }
                }
                "space" if self.player.is_some() && self.query.is_empty() => self.pause(),
                "backspace" => {
                    self.query.pop();
                    self.filter()
                }
                _ => {
                    let c = if k.key == "space" {
                        " "
                    } else {
                        k.key_char.as_deref().unwrap_or(&k.key)
                    };
                    if c.chars().count() == 1 && self.query.len() < 100 {
                        self.section = 0;
                        self.selector = 0;
                        self.query.push_str(c);
                        self.filter()
                    }
                }
            }
        }
        cx.notify()
    }
    fn nav(&self, compact: bool, rail: Pixels, cx: &Context<Self>) -> Div {
        let entry =
            |id: usize, glyph: char, label: &'static str, count: Option<usize>, nested: bool| {
                let active = match id {
                    0 | 1 => self.section == 0 && self.music == (id == 1),
                    _ => self.section == id,
                };
                row()
                    .id(("section", id))
                    .h(rems(if compact { 2.7 } else { 2.45 }))
                    .text_size(rems(0.96))
                    .flex_none()
                    .rounded_lg()
                    .px_3()
                    .when(nested && !compact, |s| s.pl(px(35.)))
                    .when(active, |s| s.bg(tone(SOFT)))
                    .text_color(tone(if active {
                        BLUE
                    } else if nested {
                        MUTED
                    } else {
                        INK
                    }))
                    .when(!nested || active, |s| s.font_weight(FontWeight::SEMIBOLD))
                    .cursor_pointer()
                    .hover(|s| s.bg(tone(HOVER)).text_color(tone(INK)))
                    .on_click(cx.listener(move |d, _, _, cx| {
                        d.status.clear();
                        d.library_filter.blur();
                        d.selector = 0;
                        d.section = if id < 2 { 0 } else { id };
                        if id < 2 {
                            d.music = id == 1;
                            d.choose(d.pick())
                        }
                        if id == 8 && d.reviewed == 0 {
                            d.check_songs(cx)
                        }
                        cx.notify()
                    }))
                    .child(icon(glyph).text_size(rems(1.1)))
                    .when(compact, |s| {
                        s.justify_center()
                            .tooltip(move |_, cx| cx.new(move |_| NavTip(label)).into())
                    })
                    .when(!compact, |s| {
                        s.child(div().flex_1().min_w_0().truncate().child(label))
                            .when_some(count, |s, n| s.child(caption(n.to_string())))
                    })
            };
        let mut links = col()
            .id("navigation")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .gap(px(2.));
        if !compact {
            links = links.child(
                row()
                    .h(px(35.))
                    .px_3()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(icon('\u{e8f1}').text_size(rems(1.1)))
                    .child("Biblioteca"),
            );
        }
        links = links
            .child(entry(
                0,
                '\u{e82d}',
                "Biblia",
                Some(self.bibles.len()),
                true,
            ))
            .child(entry(
                1,
                '\u{e8d6}',
                "Himnario",
                Some(self.songs.len()),
                true,
            ))
            .child(entry(
                3,
                '\u{e734}',
                "Favoritos",
                Some(self.prefs.favorites.len()),
                true,
            ))
            .child(entry(
                4,
                '\u{e81c}',
                "Historial",
                Some(self.prefs.history.len()),
                true,
            ))
            .child(entry(
                8,
                '\u{e7ba}',
                "Revisar himnario",
                if self.reviewed > 0 {
                    Some(self.checks.len())
                } else {
                    None
                },
                true,
            ))
            .child(div().h(px(9.)).flex_none())
            .child(entry(
                2,
                '\u{e8fd}',
                "Programa del culto",
                Some(self.queue.len()),
                false,
            ))
            .child(entry(5, '\u{e8ea}', "Control remoto", None, false));
        if !compact && let Some(remote) = &self.remote {
            links = links.child(
                caption(if remote.connected() {
                    "● Teléfono conectado"
                } else {
                    "● QR activo"
                })
                .pl(px(35.))
                .text_color(tone(0x247556)),
            );
        }
        col()
            .w(rail)
            .flex_none()
            .h_full()
            .bg(tone(RAIL))
            .p(px(10.))
            .gap(px(2.))
            .border_r_1()
            .border_color(tone(LINE))
            .child(
                row()
                    .flex_none()
                    .h(px(54.))
                    .gap_2()
                    .when(compact, |s| s.justify_center())
                    .when(!compact, |s| s.px_2())
                    .child(img(root().join("src-tauri/icons/128x128.png")).size(rems(2.4)))
                    .when(!compact, |s| {
                        s.child(
                            div()
                                .text_size(rems(1.38))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Lumen"),
                        )
                    }),
            )
            .child(links)
            .when(
                self.updates.available.is_some() && !(self.section == 6 && self.settings_tab == 5),
                |s| {
                    let open = |d: &mut Desk, _: &mut Context<Desk>| {
                        d.section = 6;
                        d.settings_tab = 5;
                        d.selector = 0;
                        d.library_filter.blur()
                    };
                    if compact {
                        s.child(tool(cx, '\u{e896}', "Actualización disponible", true, open))
                    } else {
                        s.child(
                            btn(
                                cx,
                                if self.updates.installing {
                                    format!("Descargando {}%", self.updates.progress)
                                } else {
                                    "Actualización disponible".into()
                                },
                                true,
                                open,
                            )
                            .child(icon('\u{e896}')),
                        )
                    }
                },
            )
            .child(entry(7, '\u{e897}', "¿Cómo funciona?", None, false))
            .child(entry(6, '\u{e713}', "Configuración", None, false))
            .when(!compact, |s| {
                s.child(
                    caption(format!(
                        "{} Biblias · {} videos vinculados",
                        self.bibles.len(),
                        self.linked
                    ))
                    .text_size(rems(0.79))
                    .px_3()
                    .py_1()
                    .truncate(),
                )
            })
    }
    fn books(&self, compact: bool, cx: &Context<Self>) -> Div {
        let mut side = col()
            .w(px(if compact { 202. } else { 228. }))
            .flex_none()
            .h_full()
            .p_3()
            .gap_2()
            .border_r_1()
            .border_color(tone(LINE))
            .child(
                row()
                    .justify_between()
                    .child(caption("Libros"))
                    .child(icon('\u{e82d}')),
            );
        if let Some(b) = self.bibles.get(self.bible) {
            let x = &b.verses[self.verse];
            let filter = &self.library_filter;
            let mut tabs = row().gap_1().id("testaments");
            for (i, t) in ["Todos", "A. T.", "N. T."].into_iter().enumerate() {
                tabs = tabs.child(
                    btn(cx, t, filter.testament == i, move |d, _| {
                        d.library_filter.testament = i
                    })
                    .flex_1()
                    .px_1()
                    .text_xs(),
                )
            }
            let mut grid = div()
                .flex()
                .items_start()
                .gap_1()
                .flex_wrap()
                .id(("books", filter.testament))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll();
            let mut count = 0;
            let names = "Gén Éxo Lev Núm Deut Jos Jue Rut 1Sam 2Sam 1Re 2Re 1Cr 2Cr Esd Neh Est Job Sal Prov Ecl Cant Isa Jer Lam Eze Dan Os Joel Am Abd Jon Miq Nah Hab Sof Hag Zac Mal Mat Mar Luc Juan Hech Rom 1Cor 2Cor Gál Ef Flp Col 1Tes 2Tes 1Tim 2Tim Tit Flm Heb Sant 1Pe 2Pe 1Jn 2Jn 3Jn Jud Apoc";
            for (n, name) in (1u8..=66).zip(names.split_whitespace()) {
                let Some((_, &idx)) = b.chapters.range((n, 0)..=(n, u16::MAX)).next() else {
                    continue;
                };
                if !filter.accepts(n) {
                    continue;
                }
                count += 1;
                let entry = btn(
                    cx,
                    if filter.list { book(n) } else { name },
                    n == x.book,
                    move |d, _| d.choose(Pick::Text(d.bible, idx, 1)),
                )
                .px_1()
                .text_xs()
                .h(rems(2.2))
                .when(filter.list, |s| s.w_full().justify_start().px_2())
                .when(!filter.list, |s| s.w(relative(0.31)));
                grid = grid.child(if n == x.book { primary(entry) } else { entry })
            }
            if count == 0 {
                grid = grid.child(caption("Sin coincidencias"))
            }
            side = side
                .child(caption("Traducción"))
                .child(
                    btn(cx, b.abbreviation.clone(), self.selector == 1, |d, _| {
                        d.library_filter.blur();
                        d.selector = if d.selector == 1 { 0 } else { 1 }
                    })
                    .justify_between()
                    .child(icon('\u{e70d}')),
                )
                .when(self.selector == 1, |s| s.child(self.choices(cx)))
                .child(
                    row()
                        .border_t_1()
                        .border_color(tone(LINE))
                        .pt_2()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("1. Elige un libro"),
                        )
                        .child(caption(count.to_string()))
                        .child(div().flex_1())
                        .child(
                            btn(
                                cx,
                                if filter.list { "▦" } else { "☰" },
                                false,
                                |d, _| d.library_filter.list ^= true,
                            )
                            .py_0(),
                        ),
                )
                .child(
                    row()
                        .id("book-search")
                        .cursor_text()
                        .h_9()
                        .flex_none()
                        .bg(tone(WHITE))
                        .border_1()
                        .rounded_md()
                        .border_color(tone(if filter.focused { BLUE } else { LINE }))
                        .px_2()
                        .on_click(cx.listener(|d, _, _, cx| {
                            d.library_filter.focused = true;
                            d.selector = 0;
                            cx.notify()
                        }))
                        .child(icon('\u{e721}'))
                        .child(
                            caption(if filter.focused {
                                format!("{}│", filter.query)
                            } else {
                                "Buscar un libro".into()
                            })
                            .flex_1()
                            .truncate(),
                        )
                        .when(filter.focused, |s| {
                            s.child(
                                tool(
                                    cx,
                                    '\u{e711}',
                                    "Limpiar búsqueda de libros",
                                    false,
                                    |d, _| d.library_filter.blur(),
                                )
                                .py_0()
                                .border_0()
                                .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation())),
                            )
                        }),
                )
                .child(tabs)
                .child(grid);
        }
        side.child(btn(cx, "Importar Biblia", false, Self::import_bible).child(icon('\u{e710}')))
    }
    fn choices(&self, cx: &Context<Self>) -> Div {
        let mut choices = row()
            .flex_wrap()
            .id("choices")
            .max_h(px(180.))
            .overflow_y_scroll();
        if self.selector == 2 {
            choices = choices.child(btn(
                cx,
                "Sin comparación",
                self.compare.is_none(),
                |d, _| {
                    d.compare = None;
                    d.selector = 0
                },
            ))
        }
        for (i, b) in self.bibles.iter().enumerate() {
            let compare = self.selector == 2;
            if compare && i == self.bible {
                continue;
            }
            choices = choices.child(
                btn(
                    cx,
                    if compare {
                        b.label()
                    } else {
                        b.abbreviation.clone()
                    },
                    if compare {
                        self.compare == Some(i)
                    } else {
                        self.bible == i
                    },
                    move |d, _| {
                        if compare {
                            d.compare = Some(i);
                            d.selector = 0;
                            return;
                        }
                        let v = &d.bibles[d.bible].verses[d.verse];
                        let idx = d.bibles[i].locate(v.book, v.chapter, v.verse);
                        let start = idx.unwrap_or(0);
                        let span = if idx.is_some() && d.bibles[i].valid_span(start, d.span) {
                            d.span
                        } else {
                            1
                        };
                        d.choose(Pick::Text(i, start, span));
                        if idx.is_none() {
                            d.status =
                                "Pasaje ausente en esta versión. Se abrió el primer texto.".into()
                        }
                    },
                )
                .max_w_full()
                .whitespace_normal(),
            )
        }
        col().child(choices)
    }

    fn hymn_actions(&self, cx: &Context<Self>) -> Div {
        let slide = self.slide(self.pick());
        let linked = self.songs.get(self.song).is_some_and(|h| h.path.is_some());
        let fav = self
            .entry(self.pick())
            .is_some_and(|e| self.prefs.favorites.contains(&e));
        col()
            .flex_none()
            .bg(tone(WHITE))
            .border_t_1()
            .border_color(tone(LINE))
            .px_4()
            .py_3()
            .gap_2()
            .child(
                row()
                    .child(icon('\u{e8d6}').text_color(tone(BLUE)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("{:03}   {}", self.song + 1, slide.body)),
                    )
                    .child(tool(
                        cx,
                        if fav { '\u{e735}' } else { '\u{e734}' },
                        "Marcar o quitar favorito · Ctrl + D",
                        fav,
                        |d, _| d.favorite(d.pick()),
                    ))
                    .child(tool(
                        cx,
                        '\u{e723}',
                        "Vincular video MKV",
                        false,
                        Self::attach_video,
                    ))
                    .child(tool(cx, '\u{e9d9}', "Revisar videos", false, |d, cx| {
                        d.section = 8;
                        d.check_songs(cx)
                    })),
            )
            .child(
                row()
                    .flex_wrap()
                    .children(
                        [(1, "Cantado", '\u{e720}'), (2, "Instrumental", '\u{e8d6}')]
                            .into_iter()
                            .map(|(track, name, glyph)| {
                                btn(
                                    cx,
                                    if self.track == track {
                                        format!("✓ {name}")
                                    } else {
                                        name.to_string()
                                    },
                                    self.track == track,
                                    move |d, _| d.change_track(track),
                                )
                                .child(icon(glyph))
                            }),
                    )
                    .child(div().flex_1())
                    .when(linked, |s| {
                        s.child(
                            primary(btn(cx, "Reproducir · F5", true, Self::project))
                                .child(icon('\u{e768}')),
                        )
                    })
                    .when(!linked, |s| {
                        s.child(btn(cx, "Vincular video", false, Self::attach_video))
                    }),
            )
            .child(caption(if self.track == 2 {
                "Instrumental activado · Pista 2"
            } else {
                "Instrumental desactivado · Cantado"
            }))
            .when_some(self.track_gap, |s, g| {
                s.child(
                    caption(format!("La pista instrumental termina {g} s antes."))
                        .text_color(tone(GOLD)),
                )
            })
    }
    fn reading(&self, cx: &Context<Self>) -> Div {
        let mut pane = col().flex_1().min_w_0().h_full().bg(tone(BG)).gap_0();
        if self.music {
            pane = pane.child(
                row()
                    .flex_none()
                    .px_4()
                    .pt_3()
                    .child(caption(format!(
                        "Himnario Adventista 2009   ·   {} de {} videos vinculados",
                        self.linked,
                        self.songs.len()
                    )))
                    .when(self.linked == 0, |s| {
                        s.child(btn(cx, "Elegir carpeta", false, Self::select_folder))
                    }),
            )
        } else if let Some(b) = self.bibles.get(self.bible) {
            let x = &b.verses[self.verse];
            let mut top = col()
                .gap_1()
                .px_4()
                .py_3()
                .flex_none()
                .child(
                    row()
                        .justify_between()
                        .child(caption(format!("Biblia   ›   {}", book(x.book))))
                        .child(
                            caption(b.abbreviation.clone())
                                .bg(tone(SOFT))
                                .text_color(tone(BLUE))
                                .rounded_md()
                                .px_2()
                                .py_1(),
                        ),
                )
                .child(
                    caption(if x.book <= 39 {
                        "ANTIGUO TESTAMENTO"
                    } else {
                        "NUEVO TESTAMENTO"
                    })
                    .text_color(tone(GOLD)),
                )
                .child(
                    row()
                        .flex_wrap()
                        .child(
                            div()
                                .text_size(px(25.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(book(x.book)),
                        )
                        .child(div().flex_1())
                        .child({
                            let index = b
                                .chapters
                                .range((x.book, 0)..(x.book, x.chapter))
                                .next_back()
                                .map(|(_, &i)| i);
                            tool(cx, '\u{e76b}', "Capítulo anterior", false, move |d, _| {
                                if let Some(i) = index {
                                    d.choose(Pick::Text(d.bible, i, 1))
                                }
                            })
                            .when(index.is_none(), |s| s.opacity(0.35).cursor_default())
                        })
                        .child(btn(
                            cx,
                            format!("Capítulo {}  ⌄", x.chapter),
                            self.selector == 4,
                            |d, _| d.selector = if d.selector == 4 { 0 } else { 4 },
                        ))
                        .child({
                            let index = b
                                .chapters
                                .range((x.book, x.chapter.saturating_add(1))..=(x.book, u16::MAX))
                                .next()
                                .map(|(_, &i)| i);
                            tool(cx, '\u{e76c}', "Capítulo siguiente", false, move |d, _| {
                                if let Some(i) = index {
                                    d.choose(Pick::Text(d.bible, i, 1))
                                }
                            })
                            .when(index.is_none(), |s| s.opacity(0.35).cursor_default())
                        }),
                );
            if self.selector == 2 {
                top = top.child(self.choices(cx))
            }
            pane = pane.child(top);
            let mut quick = col().gap_2().bg(tone(BG)).px_4().py_2().flex_none();
            if self.selector == 4 || (self.selector != 2 && self.query.is_empty()) {
                for chapter in [true, false] {
                    if !chapter && self.selector == 4 {
                        break;
                    }
                    let mut grid = row()
                        .gap_1()
                        .flex_wrap()
                        .flex_1()
                        .id(if chapter { "chapters" } else { "verses" })
                        .max_h(rems(if self.selector == 4 {
                            12.6
                        } else if chapter {
                            4.9
                        } else {
                            7.5
                        }))
                        .overflow_y_scroll();
                    let items: Vec<_> = if chapter {
                        b.chapters
                            .range((x.book, 0)..=(x.book, u16::MAX))
                            .map(|(&(_, c), &i)| (c, i))
                            .collect()
                    } else {
                        let start = b.chapters[&(x.book, x.chapter)];
                        b.verses[start..]
                            .iter()
                            .take_while(|v| v.book == x.book && v.chapter == x.chapter)
                            .enumerate()
                            .map(|(j, v)| (v.verse, start + j))
                            .collect()
                    };
                    for (n, i) in items {
                        let active = if chapter {
                            n == x.chapter
                        } else {
                            (self.verse..self.verse + self.span).contains(&i)
                        };
                        let button = btn(cx, n.to_string(), active, move |d, cx| {
                            let p = Pick::Text(d.bible, i, 1);
                            if chapter {
                                d.choose(p)
                            } else {
                                d.select(p, cx)
                            }
                        })
                        .w(rems(2.65))
                        .h(rems(2.3))
                        .px_1()
                        .py_0()
                        .text_base();
                        grid = grid.child(if active { primary(button) } else { button });
                    }
                    quick = quick.child(
                        row()
                            .items_start()
                            .child(
                                caption(if chapter {
                                    "2. Capítulo"
                                } else {
                                    "3. Versículo"
                                })
                                .w(rems(5.35))
                                .pt_2(),
                            )
                            .child(grid),
                    )
                }
            }
            if self.selector == 4 || (self.selector != 2 && self.query.is_empty()) {
                pane = pane.child(quick)
            }
        }
        let pages = self.hits.len().div_ceil(PAGE).max(1);
        pane = pane.child(
            row()
                .px_4()
                .py_2()
                .border_b_1()
                .border_color(tone(LINE))
                .child(caption(format!(
                    "{} {}",
                    self.hits.len(),
                    if self.music { "himnos" } else { "versículos" }
                )))
                .child(div().flex_1())
                .when(!self.music, |s| {
                    s.child(
                        btn(
                            cx,
                            self.compare
                                .map(|i| format!("Comparar · {}", self.bibles[i].abbreviation))
                                .unwrap_or("Comparar".into()),
                            self.selector == 2,
                            |d, _| d.selector = if d.selector == 2 { 0 } else { 2 },
                        )
                        .text_xs(),
                    )
                })
                .when(pages > 1, |s| {
                    s.child(tool(cx, '\u{e76b}', "Página anterior", false, |d, _| {
                        d.page = d.page.saturating_sub(1);
                        d.scroll.scroll_to_item(0)
                    }))
                    .child(caption(format!("{} / {pages}", self.page + 1)))
                    .child(tool(
                        cx,
                        '\u{e76c}',
                        "Página siguiente",
                        false,
                        move |d, _| {
                            d.page = (d.page + 1).min(pages - 1);
                            d.scroll.scroll_to_item(0)
                        },
                    ))
                }),
        );
        if !self.music
            && let Some(other) = self.compare.and_then(|j| self.bibles.get(j))
            && let Some(base) = self.bibles.get(self.bible)
        {
            pane = pane.child(
                row()
                    .flex_none()
                    .items_start()
                    .bg(tone(SOFT))
                    .px_6()
                    .py_2()
                    .gap_4()
                    .child(caption("N.º").w(px(if self.query.is_empty() { 24. } else { 95. })))
                    .children([base, other].map(|b| {
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(tone(BLUE))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(b.label())
                    })),
            );
        }
        let mut list = col()
            .gap_1()
            .p_3()
            .flex_1()
            .min_h_0()
            .id("passages")
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        for &i in self.hits.iter().skip(self.page * PAGE).take(PAGE) {
            let pick = self.result(i);
            let active = if self.music {
                i == self.song
            } else {
                (self.verse..self.verse + self.span).contains(&i)
            };
            let mut item = row()
                .id(("passage", i))
                .w_full()
                .min_w_0()
                .p_3()
                .gap_4()
                .flex_none()
                .rounded_md()
                .cursor_pointer()
                .when(self.music, |s| s.gap_2().p_2())
                .when(active, |s| {
                    s.border_l_2()
                        .border_color(tone(BLUE))
                        .bg(tone(SOFT))
                        .text_color(tone(BLUE))
                })
                .hover(|s| s.bg(tone(0xf0f3f9)))
                .on_click(cx.listener(move |d, e: &ClickEvent, _, cx| {
                    let mut p = pick;
                    if e.modifiers().shift
                        && let Pick::Text(b, v, _) = p
                    {
                        let start = v.min(d.verse);
                        let n = v.abs_diff(d.verse) + 1;
                        if d.bibles[b].valid_span(start, n) {
                            p = Pick::Text(b, start, n)
                        } else {
                            d.status = "Elige hasta seis versículos del mismo capítulo".into();
                            cx.notify();
                            return;
                        }
                    }
                    d.choose(p);
                    if e.click_count() == if d.automatic { 1 } else { 2 } {
                        d.project(cx)
                    }
                    cx.notify()
                }));
            if self.music {
                let h = &self.songs[i];
                let fav = self
                    .entry(pick)
                    .is_some_and(|e| self.prefs.favorites.contains(&e));
                item = item
                    .child(
                        row()
                            .w(px(46.))
                            .h(px(32.))
                            .justify_center()
                            .rounded_md()
                            .bg(tone(WHITE))
                            .child(caption(format!("{:03}", i + 1)).text_color(tone(BLUE))),
                    )
                    .child(div().flex_1().min_w_0().truncate().child(h.title.clone()))
                    .when(fav, |s| s.child(icon('\u{e735}').text_color(tone(GOLD))))
                    .child(
                        caption(if h.path.is_some() {
                            "MKV"
                        } else {
                            "Sin vincular"
                        })
                        .text_color(tone(if h.path.is_some() { 0x247556 } else { GOLD }))
                        .pr_2(),
                    );
            } else {
                let v = &self.bibles[self.bible].verses[i];
                item = item.items_start().child(
                    caption(if self.query.is_empty() {
                        v.verse.to_string()
                    } else {
                        v.reference()
                    })
                    .flex_none()
                    .w(px(if self.query.is_empty() { 24. } else { 95. }))
                    .pt_1(),
                );
                let text = |s: String| {
                    div()
                        .flex_1()
                        .min_w_0()
                        .whitespace_normal()
                        .font_family("Georgia")
                        .text_size(rems(if self.compare.is_some() { 1.16 } else { 1.34 }))
                        .line_height(rems(1.96))
                        .child(s)
                };
                item = item.child(text(v.text.clone()));
                if let Some(j) = self.compare {
                    let other = &self.bibles[j];
                    item = item.child(
                        text(
                            other
                                .locate(v.book, v.chapter, v.verse)
                                .map(|k| other.verses[k].text.clone())
                                .unwrap_or("Sin equivalencia".into()),
                        )
                        .text_color(tone(MUTED)),
                    )
                }
            }
            list = list.child(item)
        }
        if self.hits.is_empty() {
            list = list.child(caption(if self.query.is_empty() {
                "Cargando biblioteca…"
            } else {
                "Sin coincidencias. Prueba con otra palabra o referencia."
            }))
        }
        pane.child(list)
            .when(self.music && !self.songs.is_empty(), |s| {
                s.child(self.hymn_actions(cx))
            })
            .when(!self.music, |s| {
                s.child(
                    row()
                        .flex_none()
                        .justify_between()
                        .border_t_1()
                        .border_color(tone(LINE))
                        .px_4()
                        .py_2()
                        .child(caption(self.slide(self.pick()).title).text_color(tone(BLUE)))
                        .child(caption("Mayús + clic para ampliar")),
                )
            })
    }

    fn undo_remove(&mut self) {
        let Some(item) = self.removed.take() else {
            return;
        };
        match item {
            Removed::Program(i, p, date) => {
                let i = i.min(self.queue.len());
                self.queue.insert(i, p);
                self.added.insert(i, date);
            }
            Removed::History(i, p, date) => {
                if !self.prefs.history.contains(&p) {
                    let i = i.min(self.prefs.history.len()).min(49);
                    self.prefs.history.insert(i, p);
                    self.prefs.history_dates.insert(i, date);
                    self.prefs.history.truncate(50);
                    self.prefs.history_dates.truncate(50);
                    self.save()
                }
            }
            Removed::Favorite(i, p) => {
                if !self.prefs.favorites.contains(&p) {
                    self.prefs
                        .favorites
                        .insert(i.min(self.prefs.favorites.len()), p);
                    self.save()
                }
            }
        }
    }
    fn collection(&self, cx: &Context<Self>) -> Div {
        let program = self.section == 2;
        let favorites = self.section == 3;
        let mut pane = col().p_5().flex_1().min_w_0().h_full().bg(tone(BG));
        let items = if program {
            pane = pane.child(
                row()
                    .flex_wrap()
                    .child(action(cx, '\u{e74e}', "Guardar programa", true, |d, _| {
                        d.program(true)
                    }))
                    .child(action(cx, '\u{e8da}', "Cargar programa", false, |d, _| {
                        d.program(false)
                    }))
                    .child(caption(program_count(self.queue.len()))),
            );
            self.queue.iter().copied().map(Some).collect::<Vec<_>>()
        } else {
            let entries = if favorites {
                &self.prefs.favorites
            } else {
                &self.prefs.history
            };
            entries.iter().map(|e| e.resolve(self)).collect()
        };
        let mut list = col()
            .flex_1()
            .min_h_0()
            .id("collection")
            .overflow_y_scroll();
        if items.is_empty() {
            list = list.child(caption(if program {
                "Selecciona un pasaje o un himno y pulsa Programa en Vista previa o Ctrl + Intro."
            } else if favorites {
                "Ejemplo: busca Juan 3:16 en Biblia y pulsa la estrella de Vista previa o Ctrl + D. También funciona con himnos."
            } else {
                "Aquí aparecerán las últimas 50 selecciones proyectadas."
            }))
        }
        for (i, p) in items.into_iter().enumerate() {
            let mut line = card().id(("entry", i)).flex_none().gap_2().p_3();
            if !favorites {
                let date = if program {
                    self.added.get(i)
                } else {
                    self.prefs.history_dates.get(i)
                };
                let prefix = if program { "Añadido" } else { "Proyectado" };
                line = line.child(caption(
                    date.filter(|v| !v.is_empty())
                        .map_or_else(|| "Sin fecha".into(), |v| format!("{prefix} · {v}")),
                ));
            }
            let remove = action(cx, '\u{e74d}', "Quitar", false, move |d, _| {
                d.removed = Some(if program {
                    Removed::Program(i, d.queue.remove(i), d.added.remove(i))
                } else if favorites {
                    Removed::Favorite(i, d.prefs.favorites.remove(i))
                } else {
                    Removed::History(
                        i,
                        d.prefs.history.remove(i),
                        d.prefs.history_dates.remove(i),
                    )
                });
                if !program {
                    d.save()
                }
            })
            .text_color(tone(0xb64141));
            if let Some(p) = p {
                let slide = self.slide(p);
                line = line
                    .when(self.pick() == p, |s| s.border_color(tone(BLUE)))
                    .child(
                        row()
                            .child(caption(format!("{:02}", i + 1)))
                            .child(div().flex_1().min_w_0().truncate().child(slide.title)),
                    )
                    .child(div().font_family("Georgia").text_lg().child(slide.body));
                let mut bar = row()
                    .flex_wrap()
                    .child(action(cx, '\u{e7b3}', "Preparar", false, move |d, _| {
                        d.choose(p)
                    }))
                    .child(action(cx, '\u{e768}', "Proyectar", true, move |d, cx| {
                        d.choose(p);
                        d.project(cx)
                    }));
                if program {
                    bar = bar
                        .when(i > 0, |s| {
                            s.child(action(cx, '\u{e70e}', "Subir", false, move |d, _| {
                                d.added.swap(i, i - 1);
                                d.queue.swap(i, i - 1)
                            }))
                        })
                        .when(i + 1 < self.queue.len(), |s| {
                            s.child(action(cx, '\u{e70d}', "Bajar", false, move |d, _| {
                                d.added.swap(i, i + 1);
                                d.queue.swap(i, i + 1)
                            }))
                        })
                } else {
                    bar = bar.child(action(
                        cx,
                        '\u{e710}',
                        "Añadir al programa",
                        false,
                        move |d, _| {
                            d.choose(p);
                            d.add()
                        },
                    ))
                }
                line = line.child(bar.child(div().flex_1()).child(remove))
            } else {
                line = line.child(
                    row()
                        .child(caption("Contenido no disponible").flex_1())
                        .child(remove),
                )
            }
            list = list.child(line)
        }
        pane.child(list)
    }
    fn diagnostic_panel(&self, cx: &Context<Self>) -> Div {
        let mut list = col()
            .flex_1()
            .min_h_0()
            .id("media-checks")
            .overflow_y_scroll();
        let missing = self.checks.iter().filter(|p| p.1.is_none()).count();
        let warnings = self.checks.len() - missing;
        let total = self.songs.len();
        let fraction = self.reviewed as f32 / total.max(1) as f32;
        let phase = if self.checking {
            "Revisando"
        } else if total == 0 {
            "Esperando la biblioteca"
        } else if self.reviewed == total {
            "Revisión completa"
        } else if self.reviewed == 0 {
            "Sin revisar"
        } else {
            "Revisión parcial"
        };
        if !self.checking {
            for &(i, gap) in &self.checks {
                if gap.is_some() != self.durations {
                    continue;
                }
                let Some(h) = self.songs.get(i) else { continue };
                list = list.child(
                    card()
                        .flex_none()
                        .id(("issue", i))
                        .child(format!("{:03}    {}", i + 1, h.title))
                        .child(
                            caption(
                                gap.map(|s| format!("El instrumental termina {s} segundos antes."))
                                    .unwrap_or_else(|| "Falta el archivo MKV".into()),
                            )
                            .text_color(tone(GOLD)),
                        )
                        .child(
                            row()
                                .flex_wrap()
                                .child(action(
                                    cx,
                                    '\u{e7b3}',
                                    "Preparar himno",
                                    false,
                                    move |d, _| {
                                        d.choose(Pick::Song(i));
                                        d.section = 0
                                    },
                                ))
                                .child(action(
                                    cx,
                                    '\u{e723}',
                                    "Sustituir archivo MKV",
                                    false,
                                    move |d, cx| {
                                        d.choose(Pick::Song(i));
                                        d.attach_video(cx)
                                    },
                                )),
                        ),
                )
            }
        }
        if self.reviewed == total
            && total > 0
            && if self.durations {
                warnings == 0
            } else {
                missing == 0
            }
        {
            list = list.child(caption(if self.durations {
                "Sin diferencias detectadas en las pistas con duración disponible."
            } else {
                "Todos los archivos están vinculados."
            }));
        }
        let review = if self.checking {
            btn(cx, "Cancelar revisión", false, |d, _| {
                d.check_id += 1;
                d.checking = false;
                d.status = "Revisión cancelada. Se conservan los resultados parciales.".into();
            })
        } else {
            primary(btn(cx, "Revisar de nuevo", true, Self::check_songs))
        };
        let progress = div().h_2().rounded_full().bg(tone(LINE)).child(
            div()
                .h_full()
                .rounded_full()
                .w(relative(fraction))
                .bg(tone(BLUE)),
        );
        let summary=card().flex_none()
            .child(row().flex_wrap().child(div().flex_1().child(format!("{phase} · {} de {total} himnos",self.reviewed))).child(review))
            .child(progress)
            .child(caption("Un faltante impide reproducir el himno. Se avisa cuando el instrumental termina más de 5 segundos antes del video. Las diferencias se redondean al segundo y solo se comparan pistas con datos de duración."));
        let filters = row()
            .flex_wrap()
            .child(btn(
                cx,
                format!("Archivos faltantes · {missing}"),
                !self.durations,
                |d, _| d.durations = false,
            ))
            .child(btn(
                cx,
                format!("Avisos de duración · {warnings}"),
                self.durations,
                |d, _| d.durations = true,
            ))
            .child(div().flex_1())
            .child(btn(cx, "Ir al himnario", false, |d, _| {
                d.section = 0;
                d.choose(Pick::Song(d.song))
            }));
        col()
            .h_full()
            .flex_1()
            .min_w_0()
            .p_5()
            .child(summary)
            .child(filters)
            .child(list)
    }
    fn remote_panel(&self, cx: &Context<Self>) -> Div {
        let mut panel = col()
            .flex_1()
            .min_w_0()
            .h_full()
            .p_5()
            .child("Conecta el teléfono y la computadora a la misma red Wi-Fi privada.")
            .max_w(px(860.));
        let mut content = col()
            .id("remote-setup")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        if let Some(r) = &self.remote {
            content = content.child(
                card()
                    .flex_none()
                    .child(
                        caption(if r.connected() {
                            "● Mando conectado"
                        } else {
                            if r.page_opened {"La página recibió una visita · Sin mando conectado"}else{"Esperando que el teléfono abra la página"}
                        })
                        .text_color(tone(0x247556)),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .gap_4()
                            .child(img(r.qr.clone()).size(px(r.qr_width)).flex_none())
                            .child(
                                col()
                                    .flex_1()
                                    .min_w(px(212.))
                                    .gap_1()
                                    .child("Escanea el QR para conectarte sin escribir el PIN.")
                                    .child(
                                        div()
                                            .text_color(tone(BLUE))
                                            .child(format!("http://{}", r.address)),
                                    )
                                    .child(caption(
                                        "Si el QR no abre, escribe la dirección con http:// en el navegador del teléfono e introduce este PIN.",
                                    ))
                                    .child(heading(r.pin.clone()))
                                    .child(caption(
                                        "Quien escanee el QR podrá controlar la proyección.",
                                    )),
                            ),
                    )
                    .child(btn(
                        cx,
                        "Renovar QR y desconectar teléfonos",
                        true,
                        |d, _| match remote::Remote::start() {
                            Ok(r) => d.remote = Some(r),
                            Err(e) => d.status = e.to_string(),
                        },
                    ))
                    .child(btn(cx, "Desactivar control remoto", false, |d, _| {
                        d.remote = None
                    })),
            )
        } else {
            content = content.child(primary(btn(
                cx,
                "Activar y mostrar código QR",
                true,
                |d, _| match remote::Remote::start() {
                    Ok(r) => {
                        d.remote = Some(r);
                        d.status.clear()
                    }
                    Err(e) => d.status = e.to_string(),
                },
            )))
        }
        panel = panel.child(content);
        panel.child(caption("Usa una red de confianza. La sesión utiliza HTTP local sin cifrar. Al desactivar el mando se invalida el PIN."))
    }
    fn displays(&self, cx: &Context<Self>) -> Stateful<Div> {
        let mut displays = row().flex_wrap().id("screens");
        if *SIMULATION {
            displays = displays.child(
                col()
                    .gap_1()
                    .child(caption("SIMULACIÓN   /   16 : 9").text_color(tone(BLUE)))
                    .child(caption("Salida independiente · Audio inicial al 0 %")),
            )
        } else {
            for (i, screen) in cx.displays().iter().enumerate() {
                let size = screen.bounds().size;
                displays = displays.child(btn(
                    cx,
                    format!(
                        "{} {} · {} × {}",
                        if self.display == i {
                            "Salida"
                        } else {
                            "Pantalla"
                        },
                        i + 1,
                        f32::from(size.width),
                        f32::from(size.height)
                    ),
                    self.display == i,
                    move |d, cx| {
                        if d.display != i {
                            d.stop(cx);
                            d.display = i;
                            d.prefs.display = Some(i);
                            d.save()
                        }
                    },
                ))
            }
        }
        displays
    }
    fn monitor(&self, width: Pixels, cx: &Context<Self>) -> Div {
        let w = width - px(34. + 2.5 * self.prefs.zoom.max(0) as f32);
        let frame = |s: &Slide| {
            div()
                .w(w)
                .h(w * 0.5625)
                .flex_none()
                .rounded_lg()
                .overflow_hidden()
                .child(s.frame(w, w * 0.5625))
        };
        let slide = self.slide(self.pick());
        let fav = self
            .entry(self.pick())
            .is_some_and(|e| self.prefs.favorites.contains(&e));
        let mut selected = card()
            .flex_none()
            .p_3()
            .gap_1()
            .border_l_2()
            .border_color(tone(BLUE))
            .child(
                row()
                    .justify_between()
                    .child(
                        caption(if self.music {
                            "HIMNARIO  /  PREPARACIÓN"
                        } else {
                            "BIBLIA  /  PREPARACIÓN"
                        })
                        .text_color(tone(BLUE)),
                    )
                    .child(
                        tool(
                            cx,
                            if fav { '\u{e735}' } else { '\u{e734}' },
                            if fav {
                                "Quitar de favoritos"
                            } else {
                                "Añadir a favoritos · Ctrl + D"
                            },
                            fav,
                            |d, _| d.favorite(d.pick()),
                        )
                        .text_color(tone(GOLD))
                        .text_lg()
                        .py_0(),
                    ),
            )
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(slide.title.clone()),
            );
        if self.music {
            selected = selected.child(
                row()
                    .child(div().flex_1().min_w_0().child(slide.body.clone()))
                    .child(tool(
                        cx,
                        '\u{e77f}',
                        "Pegar título desde el portapapeles",
                        false,
                        |d, cx| {
                            if let Some(text) = cx.read_from_clipboard().and_then(|x| x.text())
                                && let Some(song) = d.songs.get_mut(d.song)
                            {
                                let title: String = text
                                    .trim()
                                    .chars()
                                    .filter(|c| !c.is_control())
                                    .take(120)
                                    .collect();
                                if !title.is_empty() {
                                    song.title = title.clone();
                                    song.keys.push_str(&fold(&title));
                                    d.prefs.song_names.insert(d.song + 1, title);
                                    d.save();
                                    d.filter()
                                }
                            }
                        },
                    )),
            )
        } else {
            selected = selected.child(
                row()
                    .child(tool(cx, '\u{e738}', "Reducir pasaje", false, |d, cx| {
                        d.span = d.span.saturating_sub(1).max(1);
                        if d.automatic {
                            d.project(cx)
                        }
                    }))
                    .child(caption(format!(
                        "{} {}",
                        self.span,
                        if self.span == 1 {
                            "versículo"
                        } else {
                            "versículos"
                        }
                    )))
                    .child(tool(cx, '\u{e710}', "Ampliar pasaje", false, |d, cx| {
                        if d.bibles
                            .get(d.bible)
                            .is_some_and(|b| b.valid_span(d.verse, d.span + 1))
                        {
                            d.span += 1;
                            if d.automatic {
                                d.project(cx)
                            }
                        }
                    })),
            )
        }
        let body = col()
            .id("monitor")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .gap_2()
            .child(
                row()
                    .flex_none()
                    .justify_between()
                    .flex_wrap()
                    .child(caption("Salida"))
                    .child(
                        btn(
                            cx,
                            if self.automatic {
                                "Automático"
                            } else {
                                "Manual"
                            },
                            self.automatic,
                            |d, _| d.automatic ^= true,
                        )
                        .text_xs()
                        .py_1(),
                    ),
            )
            .child(self.displays(cx))
            .when(self.screen.is_none(), |s| {
                s.child(
                    btn(
                        cx,
                        if self.welcome_preview {
                            "Proyectar · F6"
                        } else {
                            "Ver bienvenida"
                        },
                        false,
                        |d, cx| {
                            if d.welcome_preview {
                                d.curtain(true, cx);
                                d.welcome_preview = false
                            } else {
                                d.welcome_preview = true
                            }
                        },
                    )
                    .child(icon('\u{e7f4}')),
                )
            })
            .when(self.welcome_preview && self.screen.is_none(), |s| {
                s.child(caption("Bienvenida · Solo vista previa"))
                    .child(frame(&self.welcome()))
                    .child(btn(cx, "Cerrar vista previa", false, |d, _| {
                        d.welcome_preview = false
                    }))
            })
            .when_some(self.output.as_ref(), |s, out| {
                s.child(caption("PANTALLA DE LA IGLESIA").text_color(tone(0x247556)))
                    .child(frame(out))
            })
            .child(selected)
            .child(caption("VISTA PREVIA"))
            .child(frame(&slide))
            .child(action(
                cx,
                '\u{e710}',
                "Programa · Ctrl + Intro",
                false,
                |d, _| d.add(),
            ))
            .when(!self.music, |s| {
                s.child(action(
                    cx,
                    '\u{e790}',
                    "Editar · Ctrl + E",
                    false,
                    Self::edit_style,
                ))
            });
        col()
            .w(width)
            .flex_none()
            .h_full()
            .p_4()
            .border_l_1()
            .border_color(tone(LINE))
            .child(
                row()
                    .justify_between()
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Proyección"),
                    )
                    .child(caption(if self.cover == Some(false) {
                        "● En negro"
                    } else if self.cover == Some(true) {
                        "● Inicio"
                    } else if self.screen.is_some() {
                        "● En vivo"
                    } else {
                        "○ Sin salida"
                    })),
            )
            .child(body)
            .when(!self.music || self.section != 0, |s| {
                s.child(
                    primary(btn(
                        cx,
                        if self.music {
                            "Reproducir · F5"
                        } else {
                            "Proyectar · F5"
                        },
                        true,
                        Self::project,
                    ))
                    .py_2(),
                )
            })
    }
    fn update_scrub(&mut self, x: Pixels, finish: bool, cx: &mut Context<Self>) {
        let Some(mut drag) = self.scrub else { return };
        drag.fraction = drag.at(x);
        self.scrub = (!finish).then_some(drag);
        if drag.volume {
            self.volume_by((drag.fraction * 100.).round() as i32 - self.volume)
        } else if finish && self.length > 0 {
            self.time = (drag.fraction * self.length as f32).round() as i64;
            self.send(Control::Seek(self.time))
        }
        cx.notify()
    }
    fn media_slider(&self, volume: bool, fraction: f32, cx: &Context<Self>) -> Div {
        let bounds = std::rc::Rc::new(std::cell::Cell::new(Bounds::default()));
        let capture = bounds.clone();
        let enabled = volume || self.length > 0;
        div()
            .relative()
            .flex()
            .flex_col()
            .justify_center()
            .h(px(26.))
            .when(volume, |s| s.w(px(86.)).flex_none())
            .when(!volume, |s| s.flex_1().min_w_0())
            .child(
                div().rounded_full().bg(tone(LINE)).h(px(5.)).child(
                    div()
                        .rounded_full()
                        .bg(tone(BLUE))
                        .h_full()
                        .w(relative(fraction)),
                ),
            )
            .when(enabled, |s| {
                s.cursor_pointer().child(
                    div()
                        .absolute()
                        .left(relative(fraction))
                        .ml(px(-6.))
                        .top(px(7.))
                        .size(px(12.))
                        .bg(tone(BLUE))
                        .rounded_full(),
                )
            })
            .child(
                canvas(move |b, _, _| capture.set(b), |_, _, _, _| ())
                    .absolute()
                    .inset_0()
                    .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |d, event: &MouseDownEvent, _, cx| {
                    if enabled {
                        d.scrub = Some(Scrub {
                            bounds: bounds.get(),
                            volume,
                            fraction,
                        });
                        d.update_scrub(event.position.x, false, cx)
                    }
                }),
            )
    }
    fn controls(&self, cx: &Context<Self>) -> Div {
        let mut bar = col()
            .flex_none()
            .gap_1()
            .px_4()
            .py_2()
            .bg(tone(RAIL))
            .border_t_1()
            .border_color(tone(LINE));
        if self.player.is_some() {
            let time = self
                .scrub
                .filter(|s| !s.volume)
                .map_or(self.time.max(0), |s| {
                    (s.fraction * self.length as f32).round() as i64
                });
            let fraction = (time as f32 / self.length.max(1) as f32).clamp(0., 1.);
            let play = if self.paused {
                ('\u{e768}', "Reproducir")
            } else {
                ('\u{e769}', "Pausar")
            };
            bar = bar.child(
                row()
                    .id("player")
                    .gap_3()
                    .child(
                        row()
                            .gap_1()
                            .child(tool(
                                cx,
                                '\u{eb9e}',
                                "Retroceder 10 segundos",
                                false,
                                |d, _| d.send(Control::Seek((d.time - 10000).max(0))),
                            ))
                            .child(
                                primary(tool(cx, play.0, play.1, true, |d, _| d.pause()))
                                    .rounded_full()
                                    .size(px(40.)),
                            )
                            .child(tool(
                                cx,
                                '\u{eb9d}',
                                "Avanzar 10 segundos",
                                false,
                                |d, _| d.send(Control::Seek((d.time + 10000).min(d.length.max(0)))),
                            )),
                    )
                    .child(caption(clock(time)).w(px(42.)).text_right())
                    .child(self.media_slider(false, fraction, cx))
                    .child(caption(clock(self.length.max(0))).w(px(42.)))
                    .child(
                        row()
                            .gap_1()
                            .child(tool(cx, '\u{e720}', "Cantado", self.actual == 1, |d, _| {
                                d.track = 1;
                                d.send(Control::Track(1))
                            }))
                            .child(tool(
                                cx,
                                '\u{e8d6}',
                                "Instrumental",
                                self.actual == 2,
                                |d, _| {
                                    d.track = 2;
                                    d.send(Control::Track(2))
                                },
                            )),
                    )
                    .child(div().w_px().h_6().bg(tone(LINE)))
                    .child(tool(
                        cx,
                        if self.volume == 0 {
                            '\u{e74f}'
                        } else {
                            '\u{e767}'
                        },
                        if self.volume == 0 {
                            "Activar sonido"
                        } else {
                            "Silenciar"
                        },
                        self.volume == 0,
                        |d, _| {
                            if d.volume == 0 {
                                d.volume_by(d.audible_volume)
                            } else {
                                d.audible_volume = d.volume;
                                d.volume_by(-d.volume)
                            }
                        },
                    ))
                    .child(self.media_slider(true, self.volume as f32 / 100., cx))
                    .child(caption(format!("{}%", self.volume)).w(px(42.))),
            );
        }
        let label = if !self.status.is_empty() {
            self.status.clone()
        } else if let Some(base) = self.cover {
            if base {
                "Bienvenida".into()
            } else {
                "Pantalla en negro".into()
            }
        } else if let Some(s) = &self.output {
            format!("●  En vivo    {}", s.title)
        } else {
            format!(
                "{} Biblias    ·    {} videos locales",
                self.bibles.len(),
                self.linked
            )
        };
        bar.child(
            row()
                .id("output")
                .when(self.removed.is_some() && self.editor.is_none(), |s| {
                    s.child(action(
                        cx,
                        '\u{e7a7}',
                        "Deshacer eliminación · Ctrl + Z",
                        true,
                        |d, _| d.undo_remove(),
                    ))
                })
                .child(caption(label).truncate().flex_1().text_color(tone(
                    if self.status.is_empty() {
                        0x247556
                    } else {
                        GOLD
                    },
                )))
                .child(tool(cx, '\u{e892}', "Anterior", false, |d, cx| {
                    d.navigate(-1, cx)
                }))
                .child(tool(cx, '\u{e893}', "Siguiente", false, |d, cx| {
                    d.navigate(1, cx)
                }))
                .child(tool(
                    cx,
                    '\u{e80f}',
                    "Bienvenida",
                    self.cover == Some(true),
                    |d, cx| d.curtain(true, cx),
                ))
                .child(tool(
                    cx,
                    '\u{e91b}',
                    "Negro",
                    self.cover == Some(false),
                    |d, cx| d.curtain(false, cx),
                ))
                .when(self.cover.is_some(), |s| {
                    s.child(tool(cx, '\u{e72c}', "Restaurar", true, Self::restore))
                })
                .child(
                    tool(cx, '\u{e71a}', "Detener", false, Self::stop).text_color(tone(0xb64141)),
                ),
        )
    }
}
impl Render for Desk {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = w.viewport_size();
        DARK.set(match self.prefs.dark {
            1 => true,
            2 => matches!(
                w.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
            _ => false,
        });
        let unit = 16. + self.prefs.zoom.clamp(-2, 3) as f32 * 1.25;
        w.set_rem_size(px(unit));
        let bind_player = |view: Div| {
            view.on_mouse_move(cx.listener(|d, event: &MouseMoveEvent, _, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    d.update_scrub(event.position.x, false, cx)
                } else if d.scrub.take().is_some() {
                    cx.notify()
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|d, event: &MouseUpEvent, _, cx| {
                    d.update_scrub(event.position.x, true, cx)
                }),
            )
        };
        if let Some(e) = &mut self.editor {
            e.record_style();
            return bind_player(self.editor_view(size, cx));
        }
        let library = self.section == 0;
        let has_monitor = matches!(self.section, 0 | 2 | 3 | 4);
        let show_monitor = has_monitor && !self.hide_monitor;
        let compact = show_monitor
            && library
            && !self.music
            && size.width < px(1190. + (unit - 16.).max(0.) * 34.);
        let rail = px(if compact {
            64.
        } else if size.width < px(1180.) {
            220.
        } else if size.width < px(1320.) && library {
            226.
        } else {
            260.
        });
        let rail = rail * (unit / 16.).max(1.);
        let right = (size.width * 0.226).clamp(px(252. + (unit - 16.).max(0.) * 12.), px(358.));
        let tight = size.width - rail - if show_monitor { right } else { px(0.) } < px(725.);
        let title = match self.section {
            0 if self.music => "Himnario",
            0 => "Biblia",
            2 => "Programa del culto",
            3 => "Favoritos",
            4 => "Historial de proyección",
            5 => "Control remoto",
            6 => "Configuración",
            7 => "¿Cómo funciona?",
            _ => "Revisión del himnario",
        };
        let header = row()
            .flex_none()
            .h(px(if library { 68. } else { 78. }))
            .px_6()
            .gap_4()
            .border_b_1()
            .border_color(tone(LINE))
            .child(heading(title).flex_none())
            .when(library, |s| {
                s.child(
                    row()
                        .id("search")
                        .min_w_0()
                        .max_w(px(580.))
                        .flex_basis(px(580.))
                        .flex_shrink(1.)
                        .rounded_lg()
                        .h_10()
                        .px_3()
                        .bg(tone(WHITE))
                        .border_1()
                        .border_color(tone(if self.query.is_empty() { LINE } else { BLUE }))
                        .cursor_text()
                        .on_click(cx.listener(|d, _, w, cx| {
                            d.library_filter.blur();
                            d.focus.focus(w, cx);
                            d.section = 0;
                            cx.notify()
                        }))
                        .child(icon('\u{e721}'))
                        .child(
                            div()
                                .flex_1()
                                .truncate()
                                .text_color(tone(if self.query.is_empty() { MUTED } else { INK }))
                                .child(if !self.query.is_empty() {
                                    format!("{}│", self.query)
                                } else if self.music {
                                    "Buscar por número o título del himno…".into()
                                } else {
                                    "Ir a Juan 3:16 o buscar una palabra…".into()
                                }),
                        )
                        .when(self.query.is_empty(), |s| s.child(caption("Ctrl + L")))
                        .when(!self.query.is_empty(), |s| {
                            s.child(tool(cx, '\u{e711}', "Limpiar búsqueda", false, |d, _| {
                                d.choose(d.pick())
                            }))
                        }),
                )
            })
            .child(div().flex_1().min_w_0())
            .when(library, |s| {
                s.child(tool(
                    cx,
                    if self.music { '\u{e8da}' } else { '\u{e8e5}' },
                    if self.music {
                        "Elegir carpeta de videos"
                    } else {
                        "Importar Biblia"
                    },
                    false,
                    |d, cx| {
                        if d.music {
                            d.select_folder(cx)
                        } else {
                            d.import_bible(cx)
                        }
                    },
                ))
            })
            .when(has_monitor, |s| {
                s.child(tool(
                    cx,
                    '\u{e7f4}',
                    if show_monitor {
                        "Ocultar panel de proyección"
                    } else {
                        "Mostrar panel de proyección"
                    },
                    show_monitor,
                    |d, _| d.hide_monitor ^= true,
                ))
            })
            .when(
                !library && self.remote.as_ref().is_some_and(|r| r.connected()),
                |s| s.child(caption("● Mando conectado").text_color(tone(0x247556))),
            );
        let mut center = row().items_start().gap_0().flex_1().min_h_0();
        if library && !self.music {
            center = center.child(self.books(tight, cx))
        }
        center = center
            .child(match self.section {
                0 => self.reading(cx),
                5 => self.remote_panel(cx),
                6 => self.settings(size.width - rail, cx),
                8 => self.diagnostic_panel(cx),
                7 => self.help(cx),
                _ => self.collection(cx),
            })
            .when(show_monitor, |s| s.child(self.monitor(right, cx)));
        let show_bar = has_monitor
            || self.screen.is_some()
            || self.player.is_some()
            || self.removed.is_some()
            || !self.status.is_empty()
            || self.editor.is_some();
        bind_player(
            col()
                .size_full()
                .gap_0()
                .bg(tone(BG))
                .text_color(tone(INK))
                .font_family("Segoe UI")
                .text_sm()
                .track_focus(&self.focus)
                .on_key_down(cx.listener(Self::key))
                .child(
                    row()
                        .gap_0()
                        .flex_1()
                        .min_h_0()
                        .items_start()
                        .child(self.nav(compact, rail, cx))
                        .child(
                            col()
                                .h_full()
                                .min_w_0()
                                .flex_1()
                                .gap_0()
                                .child(header)
                                .child(center),
                        ),
                )
                .when(show_bar, |s| s.child(self.controls(cx))),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Bounds, LibraryFilter, Scrub, point, px, size};
    #[test]
    fn contrast_for_reading_and_action_labels() {
        use super::{BG, BLUE, BUTTON, DARK, GOLD, INK, MUTED, RAIL, SOFT, WHITE, tone};
        let luminance = |color: gpui::Rgba| {
            let channel = |c: f32| {
                if c <= 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
        };
        for dark in [false, true] {
            DARK.set(dark);
            for (fg, bg) in [
                (INK, BG),
                (INK, WHITE),
                (INK, BUTTON),
                (MUTED, RAIL),
                (MUTED, WHITE),
                (MUTED, BG),
                (BLUE, SOFT),
                (GOLD, WHITE),
            ] {
                let a = luminance(tone(fg));
                let b = luminance(tone(bg));
                assert!(
                    (a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5,
                    "{fg:x} / {bg:x} dark={dark}"
                );
            }
        }
        DARK.set(false);
    }
    #[test]
    fn timeline_respects_actual_track_bounds() {
        let drag = Scrub {
            volume: false,
            fraction: 0.,
            bounds: Bounds::new(point(px(120.), px(0.)), size(px(200.), px(26.))),
        };
        assert_eq!(drag.at(px(30.)), 0.);
        assert_eq!(drag.at(px(270.)), 0.75);
        assert_eq!(drag.at(px(170.)), 0.25);
        assert_eq!(drag.at(px(340.)), 1.);
    }
    #[test]
    fn library_search_respects_accents_and_testaments() {
        let mut f = LibraryFilter {
            query: "genesis".into(),
            focused: true,
            ..Default::default()
        };
        assert!(f.accepts(1));
        assert!(!f.accepts(40));
        f.testament = 2;
        assert!(!f.accepts(1));
        f.blur();
        assert!(!f.focused);
        assert_eq!((1..=66).filter(|&n| f.accepts(n)).count(), 27);
        f.testament = 1;
        assert_eq!((1..=66).filter(|&n| f.accepts(n)).count(), 39);
    }
}
