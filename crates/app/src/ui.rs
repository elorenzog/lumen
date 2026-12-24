mod editor;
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
fn tone(c: u32) -> Rgba {
    gpui::rgb(if DARK.get() {
        match c {
            BG => 0x151a22,
            WHITE => 0x202733,
            INK => 0xf1f3f7,
            MUTED => 0xb9c3d2,
            LINE => 0x364254,
            BLUE => 0x9abaff,
            SOFT => 0x273e63,
            GOLD => 0xf4cd88,
            0x247556 => 0x70d6ac,
            0xb64141 => 0xff9090,
            0xd4dff9 => 0x45597b,
            0xdce6fc | 0xe9eaf0 | 0xf0f3f9 => 0x313e52,
            _ => c,
        }
    } else {
        c
    })
}
const BG: u32 = 0xf6f5f1;
const WHITE: u32 = 0xffffff;
const INK: u32 = 0x262c32;
const LINE: u32 = 0xe5e4de;
const MUTED: u32 = 0x697079;
const BLUE: u32 = 0x315cba;
const SOFT: u32 = 0xedf1fb;
const GOLD: u32 = 0x88652f;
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
    div().text_xs().text_color(tone(MUTED)).child(s.into())
}
fn heading(s: impl Into<SharedString>) -> Div {
    div()
        .font_family("Georgia")
        .text_size(px(29.))
        .line_height(px(39.))
        .child(s.into())
}
fn icon(c: char) -> Div {
    div()
        .font_family("Segoe MDL2 Assets")
        .text_size(px(16.))
        .child(c.to_string())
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
        .bg(tone(if active { SOFT } else { WHITE }))
        .border_1()
        .border_color(tone(if active { 0xd4dff9 } else { LINE }))
        .text_color(tone(if active { BLUE } else { INK }))
        .hover(|s| s.bg(tone(0xdce6fc)).text_color(tone(BLUE)))
        .on_click(cx.listener(move |d, _, _, cx| {
            action(d, cx);
            cx.notify()
        }))
        .child(label)
}
fn primary(b: Stateful<Div>) -> Stateful<Div> {
    b.bg(gpui::rgb(BLUE))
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
            self.status = format!("Añadido al programa · {} elementos", self.queue.len())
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
    fn nav(&self, compact: bool, cx: &Context<Self>) -> Div {
        let mut side = col()
            .w(px(if compact { 66. } else { 184. }))
            .flex_none()
            .h_full()
            .p_3()
            .gap_1()
            .border_r_1()
            .border_color(tone(LINE))
            .when(!compact, |s| {
                s.child(caption("ESPACIO DE ADORACIÓN").text_size(px(10.)).p_2())
            });
        for (i, (glyph, label)) in [
            ('\u{e82d}', "Biblia"),
            ('\u{e8d6}', "Himnario"),
            ('\u{e8fd}', "Programa"),
            ('\u{e734}', "Favoritos"),
            ('\u{e81c}', "Historial"),
            ('\u{e8ea}', "Remoto"),
            ('\u{e713}', "Ajustes"),
        ]
        .into_iter()
        .enumerate()
        {
            let active = if i < 2 {
                self.section == 0 && self.music == (i == 1)
            } else {
                self.section == i
            };
            if i == 6 {
                side = side.child(div().flex_1()).child(
                    row()
                        .id("help-nav")
                        .h_10()
                        .px_2()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|s| s.bg(tone(SOFT)))
                        .on_click(cx.listener(|d, _, _, cx| {
                            d.section = 7;
                            d.selector = 0;
                            d.library_filter.blur();
                            cx.notify()
                        }))
                        .child(icon('\u{e897}'))
                        .when(!compact, |s| s.child("¿Cómo funciona?")),
                );
            }
            side = side.child(
                row()
                    .id(("nav", i))
                    .h_11()
                    .flex_none()
                    .px_2()
                    .gap_3()
                    .rounded_md()
                    .text_color(tone(if active { BLUE } else { INK }))
                    .when(active, |s| {
                        s.bg(tone(SOFT)).font_weight(FontWeight::SEMIBOLD)
                    })
                    .cursor_pointer()
                    .hover(|s| s.bg(tone(0xe9eaf0)))
                    .on_click(cx.listener(move |d, _, _, cx| {
                        d.section = if i < 2 { 0 } else { i };
                        d.status.clear();
                        d.library_filter.blur();
                        d.selector = 0;
                        if i < 2 {
                            d.music = i == 1;
                            d.choose(d.pick())
                        }
                        cx.notify()
                    }))
                    .child(icon(glyph))
                    .when(!compact, |s| s.child(label))
                    .when(compact, |s| {
                        s.justify_center()
                            .tooltip(move |_, cx| cx.new(move |_| NavTip(label)).into())
                    })
                    .when(i == 2 && !compact, |s| {
                        s.child(caption(format!("{}", self.queue.len())))
                    }),
            )
        }
        side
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
                    .child(caption("BIBLIOTECA"))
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
                .h(px(32.))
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
                                btn(cx, "×", false, |d, _| d.library_filter.blur())
                                    .py_0()
                                    .border_0()
                                    .on_click(cx.listener(|_, _, _, cx| cx.stop_propagation())),
                            )
                        }),
                )
                .child(tabs)
                .child(grid);
        }
        side.child(btn(cx, "＋ Importar Biblia", false, Self::import_bible))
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
            choices = choices.child(btn(
                cx,
                b.abbreviation.clone(),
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
            ))
        }
        col().child(choices)
    }
    fn hymn_detail(&self, cx: &Context<Self>) -> Div {
        let slide = self.slide(self.pick());
        let linked = self.songs.get(self.song).is_some_and(|h| h.path.is_some());
        col()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(tone(WHITE))
            .p_5()
            .child(
                row()
                    .justify_between()
                    .child(caption(format!("Himnario   ›   {}", slide.title)))
                    .child(caption("EDICIÓN 2009").text_color(tone(GOLD))),
            )
            .child(
                col()
                    .id("detail")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .pt_4()
                    .child(caption("HIMNARIO ADVENTISTA"))
                    .child(
                        div()
                            .text_size(px(50.))
                            .line_height(px(60.))
                            .text_color(tone(BLUE))
                            .child(format!("{:03}", self.song + 1)),
                    )
                    .child(heading(slide.body))
                    .child(caption(if linked {
                        "Video MKV vinculado"
                    } else {
                        "Sin video · Vincula un archivo MKV para reproducirlo."
                    }))
                    .child(
                        row()
                            .flex_wrap()
                            .child(btn(cx, "Vincular MKV", false, Self::attach_video))
                            .child(btn(cx, "Revisar colección", false, |d, cx| {
                                d.section = 8;
                                d.check_songs(cx)
                            })),
                    )
                    .child(
                        div()
                            .pt_4()
                            .border_t_1()
                            .border_color(tone(LINE))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Elige cómo acompañar la alabanza"),
                    )
                    .children([(1, "Cantado"), (2, "Instrumental")].into_iter().map(
                        |(track, name)| {
                            btn(cx, name, self.track == track, move |d, _| {
                                d.change_track(track)
                            })
                            .justify_between()
                            .p_3()
                            .child(icon(if self.track == track {
                                '\u{e73e}'
                            } else {
                                '\u{ecca}'
                            }))
                        },
                    ))
                    .when_some(self.track_gap, |s, g| {
                        s.child(
                            caption(format!("La pista instrumental termina {g} s antes."))
                                .text_color(tone(GOLD)),
                        )
                    })
                    .when(linked, |s| {
                        s.child(
                            primary(btn(cx, "Reproducir en pantalla", true, Self::project)).py_2(),
                        )
                    })
                    .child(btn(cx, "＋ Añadir al programa", false, |d, _| d.add())),
            )
    }
    fn reading(&self, compact: bool, cx: &Context<Self>) -> Div {
        let mut pane = col().flex_1().min_w_0().h_full().bg(tone(WHITE)).gap_0();
        if self.music {
            pane = col()
                .w(px(if compact { 220. } else { 260. }))
                .flex_none()
                .h_full()
                .gap_0()
                .border_r_1()
                .border_color(tone(LINE))
                .child(
                    col()
                        .p_3()
                        .gap_2()
                        .child(caption("HIMNARIO ADVENTISTA"))
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Himnos de 2009"),
                        )
                        .child(caption(format!("{} de 613 videos vinculados", self.linked)))
                        .child(btn(cx, "Elegir carpeta", false, Self::select_folder)),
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
                            btn(cx, "‹", false, move |d, _| {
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
                            btn(cx, "›", false, move |d, _| {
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
                        .max_h(px(if self.selector == 4 {
                            195.
                        } else if chapter {
                            66.
                        } else {
                            98.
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
                        .w(px(34.))
                        .h(px(31.))
                        .text_xs();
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
                                .w(px(76.))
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
                    s.child(btn(cx, "‹", false, |d, _| {
                        d.page = d.page.saturating_sub(1);
                        d.scroll.scroll_to_item(0)
                    }))
                    .child(caption(format!("{} / {pages}", self.page + 1)))
                    .child(btn(cx, "›", false, move |d, _| {
                        d.page = (d.page + 1).min(pages - 1);
                        d.scroll.scroll_to_item(0)
                    }))
                }),
        );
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
                item = item
                    .child(caption(format!("{:03}", i + 1)).text_color(tone(BLUE)))
                    .child(div().flex_1().min_w_0().child(h.title.clone()))
                    .child(caption("●").text_color(tone(if h.path.is_some() {
                        0x247556
                    } else {
                        LINE
                    })))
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
                        .text_size(px(if self.compare.is_some() { 18. } else { 21. }))
                        .line_height(px(31.))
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
        pane.child(list).when(!self.music, |s| {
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

    fn collection(&self, cx: &Context<Self>) -> Div {
        let program = self.section == 2;
        let favorites = self.section == 3;
        let mut pane = col()
            .p_5()
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(tone(WHITE))
            .child(caption("ESPACIO DE CULTO").text_color(tone(GOLD)))
            .child(heading(if program {
                "Programa del culto"
            } else if favorites {
                "Favoritos"
            } else {
                "Historial de proyección"
            }));
        let items = if program {
            pane = pane.child(
                row()
                    .flex_wrap()
                    .child(btn(cx, "Guardar", true, |d, _| d.program(true)))
                    .child(btn(cx, "Recuperar", false, |d, _| d.program(false)))
                    .child(btn(cx, "＋ Selección", false, |d, _| d.add())),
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
                "Selecciona un pasaje o un himno y pulsa Añadir al programa."
            } else if favorites {
                "Marca la estrella en la vista previa para conservar una selección."
            } else {
                "Aquí aparecerán las últimas 50 selecciones proyectadas."
            }))
        }
        for (i, p) in items.into_iter().enumerate() {
            let mut line = card().id(("entry", i)).flex_none();
            if let Some(p) = p {
                let slide = self.slide(p);
                line = line
                    .when(self.pick() == p, |s| s.border_color(tone(BLUE)))
                    .child(
                        row()
                            .child(caption(format!("{:02}", i + 1)))
                            .child(slide.title),
                    )
                    .child(div().font_family("Georgia").text_lg().child(slide.body));
                let mut bar = row()
                    .flex_wrap()
                    .child(btn(cx, "Preparar", false, move |d, _| d.choose(p)))
                    .child(btn(cx, "Proyectar", true, move |d, cx| {
                        d.choose(p);
                        d.project(cx)
                    }));
                if program {
                    bar = bar
                        .child(btn(cx, "↑", false, move |d, _| {
                            if i > 0 {
                                d.queue.swap(i, i - 1)
                            }
                        }))
                        .child(btn(cx, "↓", false, move |d, _| {
                            if i + 1 < d.queue.len() {
                                d.queue.swap(i, i + 1)
                            }
                        }))
                } else {
                    bar = bar.child(btn(cx, "＋ Programa", false, move |d, _| {
                        d.choose(p);
                        d.add()
                    }))
                }
                line = line.child(bar)
            } else {
                line = line.child(caption("Contenido pendiente o no disponible"))
            }
            list = list.child(
                line.child(
                    btn(cx, "Quitar", false, move |d, _| {
                        if program {
                            d.queue.remove(i);
                        } else {
                            if favorites {
                                d.prefs.favorites.remove(i);
                            } else {
                                d.prefs.history.remove(i);
                            }
                            d.save()
                        }
                    })
                    .self_start(),
                ),
            )
        }
        pane.child(list)
    }
    fn diagnostic_panel(&self, cx: &Context<Self>) -> Div {
        let mut list = col()
            .flex_1()
            .min_h_0()
            .id("media-checks")
            .overflow_y_scroll();
        if !self.checking {
            for &(i, gap) in &self.checks {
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
                                .child(btn(cx, "Preparar", false, move |d, _| {
                                    d.choose(Pick::Song(i));
                                    d.section = 0
                                }))
                                .child(btn(cx, "Sustituir MKV", false, move |d, cx| {
                                    d.choose(Pick::Song(i));
                                    d.attach_video(cx)
                                })),
                        ),
                )
            }
        }
        col().h_full().flex_1().min_w_0().p_5().child(heading("Revisión del himnario")).child(caption("Comprueba archivos ausentes y diferencias de duración cuando el MKV incluye las etiquetas de ambas pistas.")).child(row().flex_wrap().child(btn(cx,"Volver",false,|d,_|d.section=0)).child(btn(cx,"Revisar de nuevo",false,Self::check_songs)).child(if self.checking{"Revisando…".into()}else{format!("{} avisos",self.checks.len())})).child(list)
    }
    fn remote_panel(&self, cx: &Context<Self>) -> Div {
        let mut panel=col().flex_1().min_w_0().h_full().p_5().child(caption("ESPACIO DE CULTO").text_color(tone(GOLD))).child(heading("Control remoto")).child("Conecta el teléfono al mismo Wi-Fi que la computadora. Controla los pasajes, los himnos y el programa sin Internet.");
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
                            "● Listo para vincular"
                        })
                        .text_color(tone(0x247556)),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .gap_4()
                            .child(img(r.qr.clone()).size(px(198.)).flex_none())
                            .child(
                                col()
                                    .flex_1()
                                    .min_w(px(212.))
                                    .gap_1()
                                    .child("1. Escanea el QR o abre la dirección")
                                    .child(
                                        div()
                                            .text_color(tone(BLUE))
                                            .child(format!("http://{}", r.address)),
                                    )
                                    .child("2. Introduce este PIN en el teléfono")
                                    .child(heading(r.pin.clone()))
                                    .child(caption("El PIN se mantiene fuera del QR.")),
                            ),
                    )
                    .child(btn(
                        cx,
                        "Cambiar PIN y desconectar teléfonos",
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
        panel = panel.child(
            content.child(
                card()
                    .flex_none()
                    .child("Desde tu teléfono")
                    .child(caption(
                        "Biblia  ·  Busca y revisa un pasaje antes de proyectarlo.",
                    ))
                    .child(caption(
                        "Himnario  ·  Elige la pista y controla la reproducción.",
                    ))
                    .child(caption(
                        "Programa  ·  Proyecta los elementos preparados en la consola.",
                    )),
            ),
        );
        panel.child(caption("Usa una red de confianza. La sesión utiliza HTTP local sin cifrar. Al desactivar el mando se invalida el PIN."))
    }
    fn updates_panel(&self, cx: &Context<Self>) -> Div {
        let automatic = !self.prefs.manual_updates;
        card().flex_none()
            .child(format!("Actualizaciones  ·  LUMEN {}  ·  Windows x64",env!("CARGO_PKG_VERSION")))
            .child(caption("Descarga versiones estables de GitHub en segundo plano. Tú decides cuándo instalar."))
            .child(row().flex_wrap()
                .child(btn(cx,if automatic{"✓ Descarga automática"}else{"Activar descarga automática"},automatic,|d,cx|{
                    d.prefs.manual_updates^=true;
                    d.save();
                    if !d.prefs.manual_updates{d.check_updates(cx)}
                }))
                .child(btn(cx,if self.updates.busy{"Buscando…"}else{"Buscar y descargar"},false,Self::check_updates)))
            .when(!self.updates.message.is_empty(),|s|s.child(caption(self.updates.message.clone())))
            .when(self.updates.ready.is_some(),|s|s.child(primary(btn(cx,"Mostrar instalador",false,|d,cx|{
                if let Some(p)=&d.updates.ready{cx.reveal_path(p)}
            }))))
            .child(row().flex_wrap().child(btn(cx,"Ver publicaciones",false,|_,cx|cx.open_url("https://github.com/elorenzog/lumen/releases"))).child(btn(cx,"Proyecto en GitHub",false,|_,cx|cx.open_url("https://github.com/elorenzog/lumen"))))
    }
    fn settings(&self, cx: &Context<Self>) -> Div {
        col().flex_1().min_w_0().h_full().p_5().child(heading("Ajustes de proyección"))
 .child(col().flex_1().min_h_0().id("settings").overflow_y_scroll()
 .child(card().flex_none().child("Consola").child(row().flex_wrap().child(btn(cx,"Claro",self.prefs.dark==0,|d,_|{d.prefs.dark=0;d.save()})).child(btn(cx,"Oscuro",self.prefs.dark==1,|d,_|{d.prefs.dark=1;d.save()})).child(btn(cx,"Sistema",self.prefs.dark==2,|d,_|{d.prefs.dark=2;d.save()})))
 .child(row().flex_wrap().child(caption("Tamaño de interfaz")).child(btn(cx,"A −",false,|d,_|{d.prefs.zoom=(d.prefs.zoom-1).max(-2);d.save()})).child(btn(cx,"Normal",self.prefs.zoom==0,|d,_|{d.prefs.zoom=0;d.save()})).child(btn(cx,"A +",false,|d,_|{d.prefs.zoom=(d.prefs.zoom+1).min(3);d.save()}))))
 .child(card().flex_none().child("Diseño de versículos").child(caption("Edita el fondo, el texto, la cita y el separador. Guarda temas para distintos momentos del culto.")).child(primary(btn(cx,"Abrir editor de versículos",true,Self::edit_style)).self_start()))
 .child(card().flex_none().child("Pantalla de bienvenida").child(row().child(btn(cx,"Imagen completa",self.prefs.base_fit,|d,_|{d.prefs.base_fit=true;d.save()})).child(btn(cx,"Llenar pantalla",!self.prefs.base_fit,|d,_|{d.prefs.base_fit=false;d.save()}))).child(row().flex_wrap().child(btn(cx,"Cambiar imagen",false,|d,cx|d.choose_image(true,cx))).child(btn(cx,"Usar original",false,|d,_|{d.prefs.base=None;d.save()})).child(btn(cx,"Mostrar bienvenida",true,|d,cx|d.curtain(true,cx)))))
 .child(card().flex_none().child("Biblioteca local").child(row().flex_wrap().child(btn(cx,"Importar Biblias",false,Self::import_bible)).child(btn(cx,"Importar carpeta",false,|d,cx|d.import_sources(true,cx))).child(btn(cx,"Carpeta de videos",false,Self::select_folder))))
 .child(self.updates_panel(cx))
 .child(card().flex_none().child("Atajos de teclado").child("Ctrl + L   Buscar     ·     Ctrl + D   Favorito     ·     Ctrl + Intro   Añadir al programa").child("F5   Proyectar     ·     F6   Bienvenida     ·     F7   Negro     ·     F8   Detener").child("Mayús + clic   Ampliar pasaje     ·     Espacio   Pausar video")))
    }
    fn monitor(&self, width: Pixels, cx: &Context<Self>) -> Div {
        let w = width - px(34.);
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
                        "Pantalla {}  ·  {} × {}",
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
                        btn(cx, if fav { "★" } else { "☆" }, fav, |d, _| {
                            d.favorite(d.pick())
                        })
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
            selected = selected.child(slide.body.clone()).child(btn(
                cx,
                "Pegar título",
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
            ))
        } else {
            selected = selected.child(
                row()
                    .child(btn(cx, "−", false, |d, cx| {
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
                    .child(btn(cx, "＋", false, |d, cx| {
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
                    .child(caption("Pantalla de salida"))
                    .child(
                        btn(
                            cx,
                            if self.automatic {
                                "✓ Automático"
                            } else {
                                "○ Automático"
                            },
                            self.automatic,
                            |d, _| d.automatic ^= true,
                        )
                        .text_xs()
                        .py_1(),
                    ),
            )
            .child(displays)
            .child(btn(
                cx,
                if self.screen.is_some() {
                    "Cerrar proyección"
                } else {
                    "Abrir proyección"
                },
                false,
                |d, cx| {
                    if d.screen.is_some() {
                        d.stop(cx)
                    } else {
                        d.curtain(true, cx)
                    }
                },
            ))
            .when_some(self.output.as_ref(), |s, out| {
                s.child(caption("PANTALLA DE LA IGLESIA").text_color(tone(0x247556)))
                    .child(frame(out))
            })
            .when(self.screen.is_some(), |s| {
                s.child(
                    row()
                        .flex_wrap()
                        .child(
                            btn(
                                cx,
                                if self.cover == Some(false) {
                                    "Mostrar pantalla"
                                } else {
                                    "Ocultar pantalla"
                                },
                                self.cover == Some(false),
                                |d, cx| d.curtain(false, cx),
                            )
                            .text_xs(),
                        )
                        .child(
                            btn(cx, "Inicio", self.cover == Some(true), |d, cx| {
                                d.curtain(true, cx)
                            })
                            .text_xs(),
                        ),
                )
            })
            .child(selected)
            .child(
                row()
                    .justify_between()
                    .child(caption("VISTA PREVIA"))
                    .child(caption("16 : 9")),
            )
            .child(frame(&slide))
            .when(!self.music, |s| {
                s.child(btn(
                    cx,
                    "Editar diseño del versículo",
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
                            "Reproducir en pantalla"
                        } else {
                            "Mostrar en pantalla"
                        },
                        true,
                        Self::project,
                    ))
                    .py_2(),
                )
                .child(btn(cx, "＋   Añadir al programa", false, |d, _| d.add()))
            })
    }
    fn controls(&self, cx: &Context<Self>) -> Div {
        let mut bar = col()
            .flex_none()
            .gap_1()
            .px_4()
            .py_2()
            .bg(tone(WHITE))
            .border_t_1()
            .border_color(tone(LINE));
        if self.player.is_some() {
            bar = bar.child(
                row()
                    .id("player")
                    .child(btn(cx, "−10 s", false, |d, _| {
                        d.send(Control::Seek((d.time - 10000).max(0)))
                    }))
                    .child(btn(
                        cx,
                        if self.paused { "Continuar" } else { "Pausa" },
                        true,
                        |d, _| d.pause(),
                    ))
                    .child(btn(cx, "+10 s", false, |d, _| {
                        d.send(Control::Seek(d.time + 10000))
                    }))
                    .child(format!("{} / {}", clock(self.time), clock(self.length)))
                    .child(
                        div().flex_1().h_1().bg(tone(LINE)).child(
                            div()
                                .h_full()
                                .w(relative(
                                    (self.time as f32 / self.length.max(1) as f32).clamp(0., 1.),
                                ))
                                .bg(tone(BLUE)),
                        ),
                    )
                    .child(btn(cx, "Cantado", self.actual == 1, |d, _| {
                        d.send(Control::Track(1))
                    }))
                    .child(btn(cx, "Instrumental", self.actual == 2, |d, _| {
                        d.send(Control::Track(2))
                    }))
                    .child(btn(cx, "−", false, |d, _| d.volume_by(-10)))
                    .child(format!("{} %", self.volume))
                    .child(btn(cx, "+", false, |d, _| d.volume_by(10))),
            )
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
                .child(caption(label).truncate().flex_1().text_color(tone(
                    if self.status.is_empty() {
                        0x247556
                    } else {
                        GOLD
                    },
                )))
                .when(self.updates.ready.is_some() && self.section != 6, |s| {
                    s.child(btn(cx, "Actualización lista", true, |d, _| d.section = 6))
                })
                .child(btn(cx, "Anterior", false, |d, cx| d.navigate(-1, cx)))
                .child(btn(cx, "Siguiente", false, |d, cx| d.navigate(1, cx)))
                .child(btn(cx, "Bienvenida", self.cover == Some(true), |d, cx| {
                    d.curtain(true, cx)
                }))
                .child(btn(cx, "Negro", self.cover == Some(false), |d, cx| {
                    d.curtain(false, cx)
                }))
                .when(self.cover.is_some(), |s| {
                    s.child(btn(cx, "Restaurar", true, Self::restore))
                })
                .child(btn(cx, "Detener", false, Self::stop).text_color(tone(0xb64141))),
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
        w.set_rem_size(px(16. + self.prefs.zoom.clamp(-2, 3) as f32));
        if self.editor.is_some() {
            return self.editor_view(size, cx);
        }
        let wide = size.width >= px(1320.);
        let compact = size.width < px(1200.);
        let right = if wide {
            (size.width * 0.245).clamp(px(300.), px(370.))
        } else {
            if size.width < px(1060.) {
                px(258.)
            } else {
                px(292.)
            }
        };
        let header = row()
            .flex_none()
            .h(px(76.))
            .px_5()
            .gap_3()
            .bg(tone(WHITE))
            .border_b_1()
            .border_color(tone(LINE))
            .child(img(root().join("src-tauri/icons/128x128.png")).size(px(40.)))
            .child(
                col()
                    .gap_0()
                    .w(px(211.))
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("L U M E N"),
                    )
                    .child(caption("BIBLIA E HIMNARIO ADVENTISTA").text_size(px(10.))),
            )
            .child(
                row()
                    .id("search")
                    .flex_1()
                    .max_w(px(580.))
                    .flex_basis(px(580.))
                    .flex_shrink(1.)
                    .rounded_lg()
                    .h_10()
                    .px_3()
                    .bg(tone(BG))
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
                        s.child(btn(cx, "×", false, |d, _| d.choose(d.pick())))
                    }),
            )
            .child(div().flex_grow(1.).flex_basis(px(0.)))
            .child(
                div()
                    .font_family("Georgia")
                    .italic()
                    .text_color(tone(MUTED))
                    .child("La Palabra que ilumina.\nLa alabanza que inspira."),
            );
        let mut center = row()
            .items_start()
            .gap_0()
            .flex_1()
            .min_h_0()
            .child(self.nav(compact, cx));
        if self.section == 0 && !self.music {
            center = center.child(self.books(compact, cx))
        }
        center = center
            .child(match self.section {
                0 => self.reading(compact, cx),
                5 => self.remote_panel(cx),
                6 => self.settings(cx),8=>self.diagnostic_panel(cx),
 7=>col().flex_1().min_w_0().p_5().h_full().child(heading("Cómo proyectar")).child(col().id("help").flex_1().min_h_0().overflow_y_scroll()
 .child(card().flex_none().child("1   Prepara la salida").child("Conecta el proyector como pantalla extendida y elige la pantalla en Proyección. Pulsa F6 para mostrar la bienvenida."))
 .child(card().flex_none().child("2   Elige el contenido").child("En Biblia escribe Juan 3:16 y pulsa Intro. Usa Mayús y clic para ampliar el pasaje. Ctrl + E abre el editor. En Himnario escribe el número y selecciona la pista."))
 .child(card().flex_none().child("3   Proyecta").child("F5 envía la selección. F7 oculta y recupera el contenido. F8 cierra la salida y deja visible el escritorio. El envío automático aplica cada selección de la lista."))
 .child(card().flex_none().child("4   Organiza el culto").child("Ctrl + Intro agrega la selección al programa. Ordena los elementos y pulsa Guardar. En Remoto, conecta el teléfono a la misma red privada e introduce el PIN."))),

                _ => self.collection(cx),
            })
            .when(self.section==0 && self.music,|s|s.child(self.hymn_detail(cx))).child(self.monitor(right, cx));
        col()
            .size_full()
            .gap_0()
            .bg(tone(BG))
            .text_color(tone(INK))
            .font_family("Segoe UI")
            .text_sm()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(header)
            .child(center)
            .child(self.controls(cx))
    }
}

#[cfg(test)]
mod tests {
    use super::LibraryFilter;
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
