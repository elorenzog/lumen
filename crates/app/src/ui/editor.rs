use super::*;
mod picker;
use picker::{ColorPicker, Track};
mod fonts;
use fonts::FontPicker;
use std::{cell::Cell, rc::Rc};
type Field = fn(&mut Look) -> &mut i32;
type Color = fn(&mut Look) -> &mut u32;
enum Drag {
    Color(Track, Bounds<Pixels>),
    Slider(Field, i32, i32, Bounds<Pixels>),
    Move(Point<Pixels>, i32, i32, Size<Pixels>),
}
pub(crate) struct Editor {
    pub(crate) look: Look,
    previous: Look,
    undo: Vec<Look>,
    tab: usize,
    rulers: bool,
    drag: Option<Drag>,
    name: String,
    typing: bool,
    theme: Option<usize>,
    passage: Pick,
    fonts: Option<FontPicker>,
    picker: Option<ColorPicker>,
}
impl Editor {
    pub(super) fn record_style(&mut self) {
        if self.drag.is_none() && self.picker.is_none() && self.previous != self.look {
            if self.undo.len() >= 40 {
                self.undo.remove(0);
            }
            self.undo
                .push(std::mem::replace(&mut self.previous, self.look.clone()));
        }
    }
    fn undo_style(&mut self) {
        self.fonts = None;
        self.drag = None;
        if self.picker.is_some() {
            self.finish_color(false);
            return;
        }
        self.record_style();
        if let Some(old) = self.undo.pop() {
            self.look = old.clone();
            self.previous = old;
            self.theme = None;
        }
    }
    pub(crate) fn adjusting_filters(&self) -> bool {
        self.tab == 3 && matches!(self.drag, Some(Drag::Slider(..)))
    }
    pub(super) fn browse(&mut self, books: &[Bible], dir: isize) {
        if let Pick::Text(b, i, n) = self.passage
            && let Some(t) = books.get(b)
        {
            let start = i
                .saturating_add_signed(if dir > 0 { n as isize } else { dir })
                .min(t.verses.len() - 1);
            self.passage = Pick::Text(b, start, 1)
        }
    }
    fn coordinates(&mut self) -> (&mut i32, &mut i32) {
        let l = &mut self.look;
        match self.tab {
            1 => (&mut l.cite_x, &mut l.cite_y),
            2 => (&mut l.rule_x, &mut l.rule_y),
            3 => (&mut l.pan_x, &mut l.pan_y),
            _ => (&mut l.text_x, &mut l.text_y),
        }
    }
    fn drag_to(&mut self, p: Point<Pixels>) {
        match self.drag {
            Some(Drag::Color(track, b)) => {
                if let Some(picker) = &mut self.picker {
                    picker.adjust(track, p, b, &mut self.look);
                }
            }
            Some(Drag::Slider(field, lo, hi, b)) => {
                let t = ((p.x - b.origin.x) / b.size.width).clamp(0., 1.);
                *field(&mut self.look) = lo + ((hi - lo) as f32 * t).round() as i32
            }
            Some(Drag::Move(start, x, y, size)) => {
                let mut width = f32::from(size.width);
                let mut height = f32::from(size.height);
                if self.tab == 3 {
                    let (_, _, iw, ih) = self.look.crop(width, height);
                    width -= iw;
                    height -= ih
                }
                let (a, b) = self.coordinates();
                if width.abs() > 0.5 {
                    *a = (x + ((f32::from(p.x - start.x) / width) * 100.).round() as i32)
                        .clamp(0, 100)
                }
                if height.abs() > 0.5 {
                    *b = (y + ((f32::from(p.y - start.y) / height) * 100.).round() as i32)
                        .clamp(0, 100)
                }
            }
            None => {}
        }
    }
}
fn ruler(horizontal: bool, length: Pixels, value: i32) -> Div {
    let mut rail = div()
        .absolute()
        .text_color(tone(MUTED))
        .text_size(px(10.))
        .line_height(px(12.));
    rail = if horizontal {
        rail.left(px(28.)).top_0().w(length).h(px(24.))
    } else {
        rail.top(px(24.)).left_0().h(length).w(px(28.))
    };
    for n in 0..=50 {
        let offset = length * (n as f32 / 50.);
        let major = n % 5 == 0;
        let tick = px(if major { 8. } else { 4. });
        let mark = div()
            .absolute()
            .bg(tone(if n == 25 { BLUE } else { MUTED }));
        rail = rail.child(if horizontal {
            mark.left(offset).bottom_0().w_px().h(tick)
        } else {
            mark.top(offset).right_0().h_px().w(tick)
        });
        if major && (length > px(205.) || n % 10 == 0) {
            let label = div()
                .absolute()
                .w(px(20.))
                .text_center()
                .child((n * 2).to_string());
            rail = rail.child(if horizontal {
                label.left(offset - px(10.)).top_0()
            } else {
                label.top(offset - px(6.)).left_0()
            });
        }
    }
    let marker = div().absolute().bg(tone(BLUE));
    let offset = length * (value as f32 / 100.) - px(1.);
    rail.child(if horizontal {
        marker.left(offset).bottom_0().w(px(2.)).h(px(11.))
    } else {
        marker.top(offset).right_0().h(px(2.)).w(px(11.))
    })
}

fn slider(
    cx: &Context<Desk>,
    look: &Look,
    label: &'static str,
    field: Field,
    min: i32,
    max: i32,
    unit: &'static str,
) -> Stateful<Div> {
    let value = *field(&mut look.clone());
    let fraction = ((value - min) as f32 / (max - min) as f32).clamp(0., 1.);
    let bounds = Rc::new(Cell::new(Bounds::default()));
    let capture = bounds.clone();
    let track = div()
        .relative()
        .flex_1()
        .h_6()
        .flex()
        .justify_center()
        .flex_col()
        .cursor_pointer()
        .child(
            div().h(px(4.)).rounded_full().bg(tone(LINE)).child(
                div()
                    .rounded_full()
                    .h_full()
                    .w(relative(fraction))
                    .bg(tone(BLUE)),
            ),
        )
        .child(
            div()
                .absolute()
                .left(relative(fraction))
                .ml(px(-6.))
                .top(px(6.))
                .size(px(12.))
                .rounded_full()
                .bg(tone(BLUE)),
        )
        .child(
            canvas(move |b, _, _| capture.set(b), |_, _, _, _| ())
                .absolute()
                .inset_0()
                .size_full(),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |d, e: &MouseDownEvent, _, cx| {
                if let Some(ed) = &mut d.editor {
                    ed.drag = Some(Drag::Slider(field, min, max, bounds.get()));
                    ed.drag_to(e.position);
                    cx.notify()
                }
            }),
        );
    let step = |name: &'static str, n: i32| {
        btn(cx, name, false, move |d, _| {
            let v = field(&mut d.editor.as_mut().unwrap().look);
            *v = (*v + n).clamp(min, max)
        })
        .py_0()
        .w_6()
        .h_6()
    };
    row()
        .id(label)
        .flex_none()
        .child(caption(label).w(px(100.)))
        .child(step("−", -1))
        .child(track)
        .child(step("+", 1))
        .child(
            div()
                .w(px(56.))
                .text_right()
                .text_color(tone(BLUE))
                .child(format!("{value}{unit}")),
        )
}
fn colors(cx: &Context<Desk>, l: &Look, label: &'static str, field: Color) -> Stateful<Div> {
    let current = *field(&mut l.clone());
    let mut palette = row().gap_1().flex_wrap();
    for color in [
        0xffffffu32,
        0xffdfa8,
        0xe7b54a,
        0xf49272,
        0xc36284,
        0xbbadff,
        0x9dd9fa,
        0x8bdab1,
        0x316683,
        0x193558,
        0x111d32,
        0,
    ] {
        palette = palette.child(
            div()
                .id(("swatch", color as usize))
                .size_6()
                .rounded_full()
                .border_2()
                .border_color(rgb(if color == current { BLUE } else { LINE }))
                .bg(rgb(color))
                .cursor_pointer()
                .on_click(cx.listener(move |d, _, _, cx| {
                    *field(&mut d.editor.as_mut().unwrap().look) = color;
                    cx.notify()
                })),
        )
    }
    col()
        .id(label)
        .flex_none()
        .gap_1()
        .child(
            row()
                .child(caption(label))
                .child(
                    div()
                        .size_4()
                        .bg(rgb(current))
                        .border_1()
                        .border_color(tone(LINE))
                        .rounded_sm(),
                )
                .child(format!("#{current:06X}"))
                .child(
                    btn(cx, "RGB", false, move |d, _| {
                        let editor = d.editor.as_mut().unwrap();
                        editor.picker = Some(ColorPicker::new(label, field, current));
                        d.status.clear();
                    })
                    .child(icon('\u{e790}'))
                    .tooltip(|_, cx| cx.new(|_| NavTip("Elegir color personalizado")).into()),
                )
                .child(
                    tool(cx, '\u{e77f}', "Pegar color HEX", false, move |d, cx| {
                        let s = cx
                            .read_from_clipboard()
                            .and_then(|x| x.text())
                            .unwrap_or_default();
                        let hex = s.trim().trim_start_matches('#');
                        if hex.len() == 6
                            && let Ok(n) = u32::from_str_radix(hex, 16)
                        {
                            *field(&mut d.editor.as_mut().unwrap().look) = n;
                            d.status.clear()
                        } else {
                            d.status = "Copia un color de seis dígitos, por ejemplo #F4CD88".into()
                        }
                    })
                    .py_1(),
                ),
        )
        .child(palette)
}
fn option(
    cx: &Context<Desk>,
    label: &'static str,
    on: bool,
    change: fn(&mut Look),
) -> Stateful<Div> {
    btn(cx, label, on, move |d, _| {
        change(&mut d.editor.as_mut().unwrap().look)
    })
}
impl Desk {
    pub(super) fn edit_style(&mut self, _: &mut Context<Self>) {
        self.status.clear();
        self.editor = Some(Editor {
            look: self.prefs.style.clone(),
            previous: self.prefs.style.clone(),
            undo: vec![],
            tab: 0,
            rulers: true,
            drag: None,
            name: String::new(),
            typing: false,
            theme: None,
            passage: Pick::Text(self.bible, self.verse, self.span),
            fonts: None,
            picker: None,
        })
    }
    pub(super) fn editor_key(&mut self, k: &Keystroke, cx: &mut Context<Self>) {
        if k.modifiers.control && k.key == "z" {
            self.editor.as_mut().unwrap().undo_style();
            cx.notify();
            return;
        }
        if let Some(e) = &mut self.editor
            && e.picker.is_some()
        {
            match k.key.as_str() {
                "escape" => e.finish_color(false),
                "enter" => e.finish_color(true),
                _ => return,
            }
            cx.notify();
            return;
        }
        if self.editor.as_ref().is_some_and(|e| e.fonts.is_some()) {
            self.font_key(k, cx);
            cx.notify();
            return;
        }
        if k.key == "escape" {
            self.editor = None;
            cx.notify();
            return;
        }
        let e = self.editor.as_mut().unwrap();
        if e.tab == 4 && e.typing {
            match k.key.as_str() {
                "backspace" => {
                    e.name.pop();
                }
                "enter" => e.typing = false,
                "v" if k.modifiers.control => {
                    if let Some(s) = cx.read_from_clipboard().and_then(|x| x.text()) {
                        e.name = s.trim().chars().take(50).collect()
                    }
                }
                _ => {
                    let c = if k.key == "space" {
                        " "
                    } else {
                        k.key_char.as_deref().unwrap_or(&k.key)
                    };
                    if c.chars().count() == 1 && e.name.chars().count() < 50 {
                        e.name.push_str(c)
                    }
                }
            }
        } else if e.tab < 4 {
            let (x, y) = e.coordinates();
            match k.key.as_str() {
                "up" => *y = (*y - 1).max(0),
                "down" => *y = (*y + 1).min(100),
                "left" => *x = (*x - 1).max(0),
                "right" => *x = (*x + 1).min(100),
                _ => {}
            }
        }
        cx.notify()
    }
    fn commit_editor(&mut self, project: bool, cx: &mut Context<Self>) {
        let Some(ed) = self.editor.as_ref() else {
            return;
        };
        if let Some(path) = &ed.look.image
            && (!path.is_file() || ed.look.filtered() && self.video_frame(&ed.look).is_none())
        {
            self.status = "Espera a que cargue el fondo o selecciona otro archivo".into();
            return;
        }
        let p = ed.passage;
        self.prefs.style = ed.look.clone();
        if let Some(picker) = &ed.fonts {
            picker.preview(&mut self.prefs.style);
        }
        self.status.clear();
        self.save();
        if !self.status.is_empty() {
            return;
        }
        self.editor = None;
        if project {
            self.choose(p);
            self.project(cx)
        } else {
            self.status = "Diseño guardado".into()
        }
    }
    fn theme_list(&self, e: &Editor, cx: &Context<Self>) -> Div {
        let mut list = col()
            .child("Mis temas")
            .child(caption("Escribe el nombre de un diseño para conservarlo."))
            .child(
                div()
                    .id("theme-name")
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(if e.typing { BLUE } else { LINE }))
                    .p_2()
                    .cursor_text()
                    .on_click(cx.listener(|d, _, _, cx| {
                        d.editor.as_mut().unwrap().typing = true;
                        cx.notify()
                    }))
                    .child(if e.typing {
                        format!("{}│", e.name)
                    } else if e.name.is_empty() {
                        "Nombre del tema".into()
                    } else {
                        e.name.clone()
                    }),
            )
            .child(
                row()
                    .flex_wrap()
                    .child(btn(cx, "Guardar copia", true, |d, _| {
                        let ed = d.editor.as_mut().unwrap();
                        let name = ed.name.trim().to_string();
                        if name.is_empty() || d.prefs.themes.iter().any(|(n, _)| n == &name) {
                            d.status = "Escribe un nombre nuevo".into();
                            return;
                        }
                        ed.theme = Some(d.prefs.themes.len());
                        d.prefs.themes.push((name, ed.look.clone()));
                        ed.typing = false;
                        d.status = "Tema guardado".into();
                        d.save()
                    }))
                    .when(e.theme.is_some(), |s| {
                        s.child(btn(cx, "Actualizar", false, |d, _| {
                            let ed = d.editor.as_ref().unwrap();
                            if let Some(i) = ed.theme
                                && !ed.name.trim().is_empty()
                            {
                                d.prefs.themes[i] = (ed.name.trim().into(), ed.look.clone());
                                d.status = "Tema actualizado".into();
                                d.save()
                            }
                        }))
                    }),
            );
        for (i, (name, _)) in self.prefs.themes.iter().enumerate() {
            list = list.child(
                row()
                    .id(("theme", i))
                    .child(
                        btn(cx, name.clone(), e.theme == Some(i), move |d, _| {
                            let ed = d.editor.as_mut().unwrap();
                            (ed.name, ed.look) = d.prefs.themes[i].clone();
                            ed.theme = Some(i);
                            ed.typing = false;
                            d.status.clear()
                        })
                        .flex_1()
                        .min_w_0()
                        .truncate(),
                    )
                    .child(action(
                        cx,
                        '\u{e74d}',
                        "Eliminar tema",
                        false,
                        move |d, _| {
                            d.prefs.themes.remove(i);
                            d.editor.as_mut().unwrap().theme = None;
                            d.save()
                        },
                    )),
            )
        }
        list
    }
    fn tools(&self, e: &Editor, cx: &Context<Self>) -> Div {
        let l = &e.look;
        let mut panel = col().gap_3();
        let range = |label, field, min, max, unit| slider(cx, l, label, field, min, max, unit);
        if e.tab < 3 {
            let (x, y): (Field, Field) = match e.tab {
                1 => (|l| &mut l.cite_x, |l| &mut l.cite_y),
                2 => (|l| &mut l.rule_x, |l| &mut l.rule_y),
                _ => (|l| &mut l.text_x, |l| &mut l.text_y),
            };
            panel = panel
                .child(caption("POSICIÓN EN PANTALLA").text_color(tone(GOLD)))
                .child(range("Horizontal", x, 0, 100, "%"))
                .child(range("Vertical", y, 0, 100, "%"))
                .child(
                    row()
                        .child(action(cx, '\u{e70e}', "Arriba", false, move |d, _| {
                            *y(&mut d.editor.as_mut().unwrap().look) = 15
                        }))
                        .child(action(cx, '\u{e81e}', "Centro", false, move |d, _| {
                            let l = &mut d.editor.as_mut().unwrap().look;
                            *x(l) = 50;
                            *y(l) = 50
                        }))
                        .child(action(cx, '\u{e70d}', "Abajo", false, move |d, _| {
                            *y(&mut d.editor.as_mut().unwrap().look) = 85
                        })),
                )
                .child(div().h_px().bg(tone(LINE)))
        }
        match e.tab {
            0 => panel
                .child(row().child(self.font_button(e, cx)).child(tool(
                    cx,
                    '\u{e8dd}',
                    "Negrita",
                    l.bold,
                    |d, _| d.editor.as_mut().unwrap().look.bold ^= true,
                )))
                .child({
                    let mut bar = row();
                    for (i, name) in ["Izquierda", "Centrado", "Derecha", "Justificado"]
                        .into_iter()
                        .enumerate()
                    {
                        let active = if l.justify {
                            3
                        } else if l.left {
                            0
                        } else if l.right {
                            2
                        } else {
                            1
                        };
                        let mut glyph = col().gap(px(3.)).w(px(18.));
                        glyph = match i {
                            1 => glyph.items_center(),
                            2 => glyph.items_end(),
                            _ => glyph.items_start(),
                        };
                        for n in 0..4 {
                            glyph = glyph.child(
                                div()
                                    .h(px(2.))
                                    .rounded_full()
                                    .w(px(if n == 3 || (n == 1 && i != 3) {
                                        12.
                                    } else {
                                        18.
                                    }))
                                    .bg(tone(if active == i { BLUE } else { INK })),
                            );
                        }
                        bar = bar.child(
                            tool_button(cx, name, active == i, move |d, _| {
                                let l = &mut d.editor.as_mut().unwrap().look;
                                l.left = i == 0;
                                l.right = i == 2;
                                l.justify = i == 3;
                            })
                            .child(glyph),
                        );
                    }
                    bar
                })
                .child(range("Tamaño", |l| &mut l.scale, 25, 200, "%"))
                .child(range("Ancho", |l| &mut l.width, 20, 100, "%"))
                .child(range("Interlineado", |l| &mut l.leading, 100, 200, "%"))
                .child(range("Sombra", |l| &mut l.shadow, 0, 8, ""))
                .child(range("Contorno", |l| &mut l.outline, 0, 4, ""))
                .child(colors(cx, l, "Color del texto", |l| &mut l.ink)),
            1 => panel
                .child(self.font_button(e, cx))
                .child(
                    row()
                        .flex_wrap()
                        .child(option(cx, "Mostrar cita", l.reference, |l| {
                            l.reference ^= true
                        }))
                        .child(option(cx, "Mostrar versión", l.translation, |l| {
                            l.translation ^= true
                        })),
                )
                .child(range("Tamaño", |l| &mut l.cite_size, 14, 85, "‰"))
                .child(colors(cx, l, "Color de la cita", |l| &mut l.gold)),
            2 => panel
                .child(option(cx, "Mostrar separador", l.line, |l| l.line ^= true))
                .child(range("Longitud", |l| &mut l.rule_width, 1, 100, "%"))
                .child(range("Grosor", |l| &mut l.thickness, 1, 20, "‰"))
                .child(colors(cx, l, "Color de línea", |l| &mut l.rule_color)),
            3 => self.background_controls(l, cx),
            _ => self.theme_list(e, cx),
        }
    }

    fn background_controls(&self, l: &Look, cx: &Context<Self>) -> Div {
        let mut presets = row().flex_wrap();
        for (i, name) in ["Noche", "Bosque", "Ciruela", "Ocaso", "Pizarra", "Negro"]
            .into_iter()
            .enumerate()
        {
            presets = presets.child(
                btn(
                    cx,
                    name,
                    l.image.is_none() && !l.custom && l.theme == i,
                    move |d, _| {
                        let l = &mut d.editor.as_mut().unwrap().look;
                        l.image = None;
                        l.video = false;
                        l.theme = i;
                        l.custom = false;
                        l.angle = 145;
                    },
                )
                .child(div().size_4().rounded_full().bg(rgb(PALETTES[i].0))),
            )
        }
        let mut panel = col()
            .child(caption("FONDOS DE LUMEN").text_color(tone(GOLD)))
            .child(presets)
            .child(
                row()
                    .flex_wrap()
                    .child(btn(cx, "Imagen", l.image.is_some() && !l.video, |d, cx| {
                        d.choose_image(false, cx)
                    }))
                    .child(btn(cx, "Video en bucle", l.video, |d, cx| {
                        d.choose_media(false, true, cx)
                    }))
                    .child(option(
                        cx,
                        "Color y degradado",
                        l.custom && l.image.is_none(),
                        |l| {
                            l.custom = true;
                            l.image = None;
                            l.video = false
                        },
                    )),
            );
        if let Some(path) = &l.image {
            panel=panel.child(caption(path.file_name().unwrap_or_default().to_string_lossy().into_owned()).truncate())
 .child(row().flex_wrap().child(option(cx,"Cubrir",!l.contain,|l|l.contain=false)).child(option(cx,"Ajustar",l.contain,|l|l.contain=true)).child(option(cx,"Restablecer encuadre",false,Look::reset_crop)))
 .child(slider(cx,l,"Zoom",|l|&mut l.zoom,100,400,"%"))
 .child(slider(cx,l,"Horizontal",|l|&mut l.pan_x,0,100,"%"))
 .child(slider(cx,l,"Vertical",|l|&mut l.pan_y,0,100,"%"))
 .child(slider(cx,l,"Oscurecer",|l|&mut l.dim,0,95,"%"))
 .child(slider(cx,l,"Brillo",|l|&mut l.brightness,-75,75,"%"))
 .child(slider(cx,l,"Contraste",|l|&mut l.contrast,25,200,"%"))
 .child(slider(cx,l,"Saturación",|l|&mut l.saturation,0,200,"%"))
 .child(slider(cx,l,"Desenfoque",|l|&mut l.blur,0,20,""))
 .child(row().child(option(cx,"Reflejar",l.mirror,|l|l.mirror^=true)).child(option(cx,"Quitar filtros",false,|l|{l.brightness=0;l.contrast=100;l.saturation=100;l.blur=0;l.mirror=false})))
 .child(caption("Amplía el fondo para desplazarlo en ambos ejes. El archivo original se conserva."))
        } else if l.custom {
            panel = panel
                .child(colors(cx, l, "Color principal", |l| &mut l.start))
                .child(colors(cx, l, "Segundo color", |l| &mut l.end))
                .child(option(cx, "Usar color sólido", l.start == l.end, |l| {
                    l.end = l.start
                }))
                .child(slider(cx, l, "Ángulo", |l| &mut l.angle, 0, 360, "°"))
        }
        panel
    }
    pub(super) fn editor_view(&self, size: Size<Pixels>, cx: &Context<Self>) -> Div {
        let e = self.editor.as_ref().unwrap();
        let mut slide = self.slide(e.passage);
        slide.look = e.look.clone();
        if let Some(picker) = &e.fonts {
            picker.preview(&mut slide.look);
        }
        slide.motion = self.video_frame(&e.look);
        if e.adjusting_filters() && slide.motion.is_none() && e.look.filtered() {
            slide.motion = self
                .streams
                .iter()
                .find(|(k, _)| Some(&k.0) == e.look.image.as_ref())
                .and_then(|(_, s)| s.current())
        }
        let chrome = if self.player.is_some() { 358. } else { 300. };
        let scale = (16. + self.prefs.zoom.clamp(0, 3) as f32 * 1.25) / 16.;
        let width = (size.width - px(496.))
            .min((size.height - px(chrome * scale)) * 1.777778)
            .max(px(250.));
        let height = width * 0.5625;
        let mut tabs = row().flex_wrap();
        for (i, label) in ["Texto", "Cita", "Línea", "Fondo", "Temas"]
            .into_iter()
            .enumerate()
        {
            tabs = tabs.child(action(
                cx,
                ['\u{e8d2}', '\u{e8a5}', '\u{e738}', '\u{eb9f}', '\u{e790}'][i],
                label,
                e.tab == i,
                move |d, _| {
                    let e = d.editor.as_mut().unwrap();
                    e.tab = i;
                    e.finish_color(true);
                    e.fonts = None;
                    e.typing = i == 4;
                    d.status.clear()
                },
            ))
        }
        let selection = Selection {
            active: e.tab,
            ..Default::default()
        };
        let hits = selection.clone();
        let (x, y) = match e.tab {
            1 => (e.look.cite_x, e.look.cite_y),
            2 => (e.look.rule_x, e.look.rule_y),
            3 => (e.look.pan_x, e.look.pan_y),
            _ => (e.look.text_x, e.look.text_y),
        };
        let preview = div()
            .id("preview")
            .relative()
            .flex_none()
            .w(width)
            .h(height)
            .overflow_hidden()
            .cursor_move()
            .child(slide.editable_frame(width, height, Some(selection)))
            .when(
                e.rulers && e.tab < 3 && matches!(e.drag, Some(Drag::Move(..))),
                |s| {
                    s.child(
                        div()
                            .absolute()
                            .top_0()
                            .left(relative(x as f32 / 100.))
                            .w_px()
                            .h_full()
                            .bg(rgba(0x75dfffaa)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top(relative(y as f32 / 100.))
                            .h_px()
                            .w_full()
                            .bg(rgba(0x75dfffaa)),
                    )
                },
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |d, event: &MouseDownEvent, _, cx| {
                    if d.editor.as_ref().is_some_and(|e| e.picker.is_some()) {
                        return;
                    }
                    let e = d.editor.as_mut().unwrap();
                    e.tab = hits.hit(event.position);
                    e.fonts = None;
                    e.typing = false;
                    let tab = e.tab;
                    let (x, y) = e.coordinates();
                    // Start at the visible center even if a preset pushed the block against an edge.
                    let (a, b) = if let Some(Some(area)) = hits.areas.get().get(tab) {
                        let anchor = |value: i32, extent: Pixels, total: Pixels| {
                            let half = (extent / total * 50.).min(50.);
                            (value as f32).clamp(half, 100. - half).round() as i32
                        };
                        (
                            anchor(*x, area.size.width, width),
                            anchor(*y, area.size.height, height),
                        )
                    } else {
                        (*x, *y)
                    };
                    e.drag = Some(Drag::Move(event.position, a, b, gpui::size(width, height)));
                    cx.notify()
                }),
            );
        let board = div()
            .relative()
            .flex_none()
            .w(width + px(28.))
            .h(height + px(24.))
            .pl(px(28.))
            .pt(px(24.))
            .when(e.rulers, |s| {
                s.child(ruler(true, width, x))
                    .child(ruler(false, height, y))
            })
            .child(preview);
        let main = col()
            .flex_1()
            .min_w_0()
            .h_full()
            .p_4()
            .items_center()
            .justify_center()
            .child(
                row()
                    .w(width)
                    .child(caption(slide.title.clone()).truncate().flex_1())
                    .child(caption(format!("X {x}%   Y {y}%")))
                    .child(tool(
                        cx,
                        '\u{e8a9}',
                        "Mostrar u ocultar reglas",
                        e.rulers,
                        |d, _| d.editor.as_mut().unwrap().rulers ^= true,
                    )),
            )
            .child(board)
            .child(caption(
                "Arrastra o usa las flechas. Las guías no se proyectan.",
            ));
        let controls = col()
            .bg(tone(WHITE))
            .w(px(414.))
            .flex_none()
            .h_full()
            .p_4()
            .border_l_1()
            .border_color(tone(LINE))
            .child(tabs.flex_none())
            .child(if let Some(picker) = &e.picker {
                picker.panel(&e.look, cx).into_any_element()
            } else if let Some(picker) = &e.fonts {
                self.font_list(picker, cx).into_any_element()
            } else {
                div()
                    .flex_1()
                    .min_h_0()
                    .id(("panel", e.tab))
                    .overflow_y_scroll()
                    .child(self.tools(e, cx))
                    .into_any_element()
            });
        col()
            .size_full()
            .gap_0()
            .bg(tone(BG))
            .text_color(tone(INK))
            .font_family("Segoe UI")
            .text_sm()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .on_mouse_move(cx.listener(|d, event: &MouseMoveEvent, _, cx| {
                if let Some(ed) = &mut d.editor
                    && ed.drag.is_some()
                {
                    if event.pressed_button == Some(MouseButton::Left) {
                        ed.drag_to(event.position);
                        cx.notify()
                    } else {
                        ed.drag = None
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|d, _, _, cx| {
                    cx.notify();
                    if let Some(ed) = &mut d.editor {
                        ed.drag = None
                    }
                }),
            )
            .child(
                row()
                    .flex_none()
                    .px_5()
                    .h_16()
                    .bg(tone(WHITE))
                    .border_b_1()
                    .border_color(tone(LINE))
                    .child(icon('\u{e790}').text_color(tone(BLUE)))
                    .child(
                        heading("Diseño de versículos")
                            .text_size(rems(1.25))
                            .min_w_0()
                            .truncate(),
                    )
                    .when(!e.undo.is_empty() || e.picker.is_some(), |s| {
                        s.child(
                            action(cx, '\u{e7a7}', "Deshacer", false, |d, _| {
                                d.editor.as_mut().unwrap().undo_style()
                            })
                            .tooltip(|_, cx| cx.new(|_| NavTip("Deshacer · Ctrl + Z")).into()),
                        )
                    })
                    .child(div().flex_1())
                    .child(action(cx, '\u{e72c}', "Restablecer", false, |d, _| {
                        let e = d.editor.as_mut().unwrap();
                        e.fonts = None;
                        e.finish_color(true);
                        e.look = Look::default();
                    }))
                    .child(action(cx, '\u{e711}', "Cancelar", false, |d, _| {
                        d.editor = None
                    }))
                    .child(action(cx, '\u{e74e}', "Guardar", false, |d, cx| {
                        d.commit_editor(false, cx)
                    }))
                    .child(primary(action(
                        cx,
                        '\u{e7f4}',
                        "Guardar y proyectar",
                        true,
                        |d, cx| d.commit_editor(true, cx),
                    ))),
            )
            .child(row().gap_0().flex_1().min_h_0().child(main).child(controls))
            .child(self.controls(cx))
    }
}
