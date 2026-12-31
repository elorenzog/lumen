use super::*;

pub(super) struct FontPicker {
    cite: bool,
    names: Vec<String>,
    matches: Vec<usize>,
    query: String,
    cursor: usize,
    scroll: UniformListScrollHandle,
}

impl FontPicker {
    fn new(mut names: Vec<String>, cite: bool, current: &str) -> Self {
        names.retain(|name| !name.trim().is_empty());
        names.sort_by_cached_key(|name| name.to_lowercase());
        names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        let cursor = names.iter().position(|name| name == current).unwrap_or(0);
        let scroll = UniformListScrollHandle::new();
        if cursor > 0 {
            scroll.scroll_to_item(cursor, ScrollStrategy::Center);
        }
        Self {
            cite,
            matches: (0..names.len()).collect(),
            names,
            query: String::new(),
            cursor,
            scroll,
        }
    }

    fn filter(&mut self) {
        let needle = self.query.trim().to_lowercase();
        self.matches = (0..self.names.len())
            .filter(|&i| self.names[i].to_lowercase().contains(&needle))
            .collect();
        self.matches.sort_by_key(|&i| {
            let name = self.names[i].to_lowercase();
            if name == needle {
                0
            } else if name.starts_with(&needle) {
                1
            } else {
                2
            }
        });
        self.cursor = 0;
        self.scroll = UniformListScrollHandle::new();
    }

    pub(super) fn preview(&self, look: &mut Look) {
        if let Some(&i) = self.matches.get(self.cursor) {
            let target = if self.cite {
                &mut look.cite_font
            } else {
                &mut look.text_font
            };
            *target = Some(self.names[i].clone());
        }
    }
}

impl Editor {
    fn choose_font(&mut self, index: usize) {
        if let Some(mut picker) = self.fonts.take() {
            picker.cursor = index;
            picker.preview(&mut self.look);
        }
    }
}

impl Desk {
    pub(super) fn font_key(&mut self, k: &Keystroke, cx: &mut Context<Self>) {
        let e = self.editor.as_mut().unwrap();
        let Some(p) = &mut e.fonts else { return };
        match k.key.as_str() {
            "escape" => {
                e.fonts = None;
                return;
            }
            "enter" => {
                let index = p.cursor;
                if !p.matches.is_empty() {
                    e.choose_font(index)
                }
                return;
            }
            "up" | "down" if !p.matches.is_empty() => {
                p.cursor = if k.key == "up" {
                    p.cursor.saturating_sub(1)
                } else {
                    (p.cursor + 1).min(p.matches.len() - 1)
                };
                p.scroll.scroll_to_item(p.cursor, ScrollStrategy::Center);
                return;
            }
            "backspace" => {
                p.query.pop();
            }
            "v" if k.modifiers.control => {
                if let Some(text) = cx.read_from_clipboard().and_then(|v| v.text()) {
                    p.query = text.trim().chars().take(100).collect()
                }
            }
            _ if !k.modifiers.control && !k.modifiers.alt => {
                let s = if k.key == "space" {
                    " "
                } else {
                    k.key_char.as_deref().unwrap_or(&k.key)
                };
                if s.chars().count() != 1 || p.query.chars().count() >= 100 {
                    return;
                }
                p.query.push_str(s);
            }
            _ => return,
        }
        p.filter();
    }

    pub(super) fn font_button(&self, e: &Editor, cx: &Context<Self>) -> Stateful<Div> {
        let cite = e.tab == 1;
        let name = e.look.family(cite).to_owned();
        row()
            .id("choose-font")
            .flex_1()
            .min_w_0()
            .h(px(40.))
            .px_3()
            .bg(tone(BUTTON))
            .border_1()
            .border_color(tone(EDGE))
            .rounded_md()
            .cursor_pointer()
            .hover(|s| s.bg(tone(HOVER)))
            .child(caption("Fuente"))
            .child(div().flex_1().min_w_0().truncate().child(name))
            .child(icon('\u{e70d}').text_size(px(12.)))
            .on_click(cx.listener(move |d, _, _, cx| {
                let e = d.editor.as_mut().unwrap();
                e.fonts = Some(FontPicker::new(
                    cx.text_system().all_font_names(),
                    cite,
                    e.look.family(cite),
                ));
                cx.notify()
            }))
    }

    pub(super) fn font_list(&self, p: &FontPicker, cx: &Context<Self>) -> Div {
        let count = p.matches.len();
        col()
            .flex_1()
            .min_h_0()
            .gap_2()
            .child(
                row()
                    .child(tool(
                        cx,
                        '\u{e72b}',
                        "Volver sin cambiar la fuente",
                        false,
                        |d, _| d.editor.as_mut().unwrap().fonts = None,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(if p.cite {
                                "Fuente de la cita"
                            } else {
                                "Fuente del versículo"
                            }),
                    )
                    .child(caption(format!("{count} de {}", p.names.len()))),
            )
            .child(
                row()
                    .h(px(40.))
                    .px_2()
                    .flex_none()
                    .border_1()
                    .border_color(tone(BLUE))
                    .rounded_md()
                    .child(icon('\u{e721}'))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(if p.query.is_empty() {
                                "Escribe para buscar…".into()
                            } else {
                                format!("{}│", p.query)
                            }),
                    )
                    .when(!p.query.is_empty(), |s| {
                        s.child(tool(cx, '\u{e711}', "Limpiar filtro", false, |d, _| {
                            if let Some(p) = d.editor.as_mut().and_then(|e| e.fonts.as_mut()) {
                                p.query.clear();
                                p.filter()
                            }
                        }))
                    }),
            )
            .when(count == 0, |s| {
                s.child(caption(
                    "No se encontraron fuentes. Prueba con otro nombre.",
                ))
            })
            .when(count > 0, |s| {
                s.child(
                    uniform_list(
                        "windows-fonts",
                        count,
                        cx.processor(|d, range: std::ops::Range<usize>, _, cx| {
                            let Some(p) = d.editor.as_ref().and_then(|e| e.fonts.as_ref()) else {
                                return vec![];
                            };
                            range
                                .filter_map(|i| {
                                    let name = &p.names[*p.matches.get(i)?];
                                    Some(
                                        row()
                                            .id(("font", i))
                                            .w_full()
                                            .h(px(42.))
                                            .rounded_md()
                                            .px_2()
                                            .cursor_pointer()
                                            .when(i == p.cursor, |s| {
                                                s.bg(tone(SOFT)).text_color(tone(BLUE))
                                            })
                                            .hover(|s| s.bg(tone(HOVER)))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .truncate()
                                                    .child(name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .font_family(name.clone())
                                                    .text_size(px(19.))
                                                    .line_height(px(28.))
                                                    .w(px(87.))
                                                    .overflow_hidden()
                                                    .whitespace_nowrap()
                                                    .child("Aa 123"),
                                            )
                                            .on_click(cx.listener(move |d, _, _, cx| {
                                                if let Some(e) = &mut d.editor {
                                                    e.choose_font(i)
                                                }
                                                cx.notify()
                                            })),
                                    )
                                })
                                .collect::<Vec<_>>()
                        }),
                    )
                    .track_scroll(&p.scroll)
                    .flex_1()
                    .min_h_0()
                    .w_full(),
                )
            })
            .child(caption(
                "↑ ↓ Vista previa    ·    Intro Elegir    ·    Esc Volver",
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::{FontPicker, Look};
    #[test]
    fn search_preserves_windows_names_and_separates_citation() {
        let mut p = FontPicker::new(
            ["Arial Black", "Arial", "Arial", "Noto Sans", ""]
                .map(String::from)
                .into(),
            true,
            "Noto Sans",
        );
        assert_eq!(p.names.len(), 3);
        let mut look = Look::default();
        p.preview(&mut look);
        assert_eq!(look.family(true), "Noto Sans");
        p.query = "aRIal".into();
        p.filter();
        assert_eq!(p.matches.len(), 2);
        p.preview(&mut look);
        assert_eq!(look.family(true), "Arial");
        assert_eq!(look.family(false), "Georgia");
        p.query = "no match".into();
        p.filter();
        p.preview(&mut look);
        assert_eq!(look.family(true), "Arial");
    }
}
