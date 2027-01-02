use super::*;

#[derive(Clone, Copy)]
pub(super) enum Track {
    Plane,
    Hue,
    Channel(u32),
}

pub(super) struct ColorPicker {
    label: &'static str,
    field: Color,
    original: u32,
    hue: f32,
    saturation: f32,
    value: f32,
}

impl Editor {
    pub(super) fn finish_color(&mut self, accept: bool) {
        if let Some(picker) = self.picker.take() {
            self.drag = None;
            if !accept {
                *(picker.field)(&mut self.look) = picker.original;
            }
        }
    }
}

fn replace_channel(color: u32, shift: u32, value: i32) -> u32 {
    (color & !(255 << shift)) | ((value.clamp(0, 255) as u32) << shift)
}

impl ColorPicker {
    pub(super) fn new(label: &'static str, field: Color, original: u32) -> Self {
        let mut picker = Self {
            label,
            field,
            original,
            hue: 0.,
            saturation: 0.,
            value: 0.,
        };
        picker.sync(original);
        picker
    }

    fn sync(&mut self, color: u32) {
        let c = rgb(color);
        let hi = c.r.max(c.g).max(c.b);
        let lo = c.r.min(c.g).min(c.b);
        // Grays have no unique hue. Keep the user's last hue when crossing gray.
        if hi > lo {
            self.hue = Hsla::from(c).h;
        }
        self.value = hi;
        self.saturation = if hi > 0. { (hi - lo) / hi } else { 0. };
    }

    fn color(&self) -> u32 {
        let pure = hsla(self.hue % 1., 1., 0.5, 1.).to_rgb();
        let channel =
            |c: f32| ((1. - (1. - c) * self.saturation) * self.value * 255.).round() as u32;
        (channel(pure.r) << 16) | (channel(pure.g) << 8) | channel(pure.b)
    }

    pub(super) fn adjust(
        &mut self,
        track: Track,
        p: Point<Pixels>,
        b: Bounds<Pixels>,
        look: &mut Look,
    ) {
        if b.size.width <= px(0.) || b.size.height <= px(0.) {
            return;
        }
        let x = ((p.x - b.origin.x) / b.size.width).clamp(0., 1.);
        let target = (self.field)(look);
        match track {
            Track::Plane => {
                self.saturation = x;
                self.value = 1. - ((p.y - b.origin.y) / b.size.height).clamp(0., 1.);
            }
            Track::Hue => self.hue = x,
            Track::Channel(shift) => {
                *target = replace_channel(*target, shift, (x * 255.).round() as i32);
                self.sync(*target);
                return;
            }
        }
        *target = self.color();
    }

    fn track(cx: &Context<Desk>, track: Track, bar: Div, x: f32, y: f32) -> Div {
        let bounds = Rc::new(Cell::new(Bounds::default()));
        let capture = bounds.clone();
        bar.relative()
            .flex_none()
            .cursor_pointer()
            .child(
                div()
                    .absolute()
                    .left(relative(x))
                    .top(relative(y))
                    .ml(px(-8.))
                    .mt(px(-8.))
                    .size(px(16.))
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(0))
                    .child(
                        div()
                            .size_full()
                            .rounded_full()
                            .border_2()
                            .border_color(rgb(WHITE)),
                    ),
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
                        ed.drag = Some(Drag::Color(track, bounds.get()));
                        ed.drag_to(e.position);
                        cx.notify();
                    }
                }),
            )
    }

    pub(super) fn panel(&self, look: &Look, cx: &Context<Desk>) -> Stateful<Div> {
        let current = *(self.field)(&mut look.clone());
        let plane = div()
            .w_full()
            .h(px(166.))
            .bg(linear_gradient(
                90.,
                linear_color_stop(rgb(WHITE), 0.),
                linear_color_stop(hsla(self.hue % 1., 1., 0.5, 1.), 1.),
            ))
            .child(div().size_full().bg(linear_gradient(
                180.,
                linear_color_stop(rgba(0), 0.),
                linear_color_stop(rgb(0), 1.),
            )));
        let mut hue = row().gap_0().w_full().h_5();
        let stops = [
            0xff0000, 0xffff00, 0x00ff00, 0x00ffff, 0x0000ff, 0xff00ff, 0xff0000,
        ];
        for pair in stops.windows(2) {
            hue = hue.child(div().flex_1().h_full().bg(gradient(pair[0], pair[1])));
        }
        let sample = |color| {
            row()
                .gap_1()
                .child(
                    div()
                        .size_5()
                        .rounded_sm()
                        .border_1()
                        .border_color(tone(EDGE))
                        .bg(rgb(color)),
                )
                .child(format!("#{color:06X}"))
        };
        let mut body = col()
            .p_2()
            .gap_4()
            .child(
                row()
                    .justify_between()
                    .child(self.label)
                    .child(sample(self.original))
                    .child(icon('\u{e72a}'))
                    .child(sample(current)),
            )
            .child(Self::track(
                cx,
                Track::Plane,
                plane,
                self.saturation,
                1. - self.value,
            ))
            .child(Self::track(cx, Track::Hue, hue, self.hue, 0.5));
        for (name, shift) in [("Rojo", 16), ("Verde", 8), ("Azul", 0)] {
            let value = ((current >> shift) & 255) as i32;
            let step = |label: &'static str, delta: i32| {
                btn(cx, label, false, move |d, _| {
                    let ed = d.editor.as_mut().unwrap();
                    if let Some(picker) = &mut ed.picker {
                        let target = (picker.field)(&mut ed.look);
                        *target = replace_channel(
                            *target,
                            shift,
                            ((*target >> shift) & 255) as i32 + delta,
                        );
                        picker.sync(*target);
                    }
                })
                .size_7()
                .p_0()
            };
            let bar = div().w_full().h_4().rounded_sm().bg(gradient(
                replace_channel(current, shift, 0),
                replace_channel(current, shift, 255),
            ));
            body = body.child(
                row()
                    .id(name)
                    .child(caption(name).w_10())
                    .child(step("−", -1))
                    .child(div().flex_1().mx_1().child(Self::track(
                        cx,
                        Track::Channel(shift),
                        bar,
                        value as f32 / 255.,
                        0.5,
                    )))
                    .child(step("+", 1))
                    .child(div().w_8().text_right().child(value.to_string())),
            );
        }
        col()
            .id("rgb-picker")
            .min_h_0()
            .flex_1()
            .child(
                div()
                    .id("rgb-scroll")
                    .overflow_y_scroll()
                    .min_h_0()
                    .child(body),
            )
            .child(
                row()
                    .justify_end()
                    .flex_none()
                    .child(btn(cx, "Cancelar", false, |d, _| {
                        d.editor.as_mut().unwrap().finish_color(false)
                    }))
                    .child(primary(btn(cx, "Aplicar color", true, |d, _| {
                        d.editor.as_mut().unwrap().finish_color(true)
                    }))),
            )
    }
}

fn gradient(a: u32, b: u32) -> Background {
    linear_gradient(
        90.,
        linear_color_stop(rgb(a), 0.),
        linear_color_stop(rgb(b), 1.),
    )
}

#[cfg(test)]
mod tests {
    use super::{Bounds, ColorPicker, Look, Track, point, px, replace_channel, size};
    #[test]
    fn mouse_selects_exact_rgb_and_clamps_to_edges() {
        let mut look = Look::default();
        let mut p = ColorPicker::new("", |l| &mut l.ink, 0xffffff);
        let b = Bounds::new(point(px(0.), px(0.)), size(px(300.), px(100.)));
        p.adjust(Track::Hue, point(px(100.), px(0.)), b, &mut look);
        p.adjust(Track::Plane, point(px(350.), px(-10.)), b, &mut look);
        assert_eq!(look.ink, 0x00ff00);
        p.adjust(Track::Channel(16), point(px(150.), px(0.)), b, &mut look);
        assert_eq!(look.ink, 0x80ff00);
        p.adjust(Track::Plane, point(px(300.), px(120.)), b, &mut look);
        assert_eq!(look.ink, 0);
    }
    #[test]
    fn rgb_roundtrip() {
        for r in (0..=255).step_by(5) {
            for g in (0..=255).step_by(5) {
                for b in (0..=255).step_by(5) {
                    let c = r << 16 | g << 8 | b;
                    assert_eq!(ColorPicker::new("", |l| &mut l.ink, c).color(), c);
                }
            }
        }
    }
    #[test]
    fn cancel_restores_original_and_apply_keeps_preview() {
        for accept in [false, true] {
            let mut editor = super::Editor {
                look: Look::default(),
                previous: Look::default(),
                undo: vec![],
                tab: 0,
                rulers: true,
                drag: None,
                name: String::new(),
                typing: false,
                theme: None,
                passage: super::Pick::Text(0, 0, 1),
                fonts: None,
                picker: Some(ColorPicker::new("", |l| &mut l.ink, 0x123456)),
            };
            editor.previous.ink = 0x123456;
            editor.look.ink = 0xabcdef;
            editor.record_style();
            assert!(editor.undo.is_empty());
            editor.finish_color(accept);
            assert!(editor.picker.is_none());
            assert_eq!(editor.look.ink, if accept { 0xabcdef } else { 0x123456 });
            editor.record_style();
            assert_eq!(editor.undo.len(), usize::from(accept));
            editor.undo_style();
            assert_eq!(editor.look.ink, 0x123456);
        }
    }
    #[test]
    fn precise_channels() {
        for shift in [0, 8, 16] {
            for v in 0..=255 {
                let c = replace_channel(0x123456, shift, v);
                assert_eq!((c >> shift) & 255, v as u32);
                assert_eq!(c & !(255 << shift), 0x123456 & !(255 << shift));
            }
        }
        assert_eq!(replace_channel(0, 16, -1), 0);
        assert_eq!(replace_channel(0, 8, 256), 0x00ff00);
    }
}
