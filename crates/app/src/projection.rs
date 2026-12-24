use super::*;
use serde::{Deserialize, Serialize};
pub const PALETTES: [(u32, u32); 6] = [
    (0x263e6f, 0x0c1225),
    (0x265a5b, 0x081c22),
    (0x63375e, 0x201630),
    (0x9c5339, 0x301d29),
    (0x304365, 0x273545),
    (0, 0),
];
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Look {
    pub theme: usize,
    pub image: Option<PathBuf>,
    pub video: bool,
    pub aspect: f32,
    pub zoom: i32,
    pub pan_x: i32,
    pub pan_y: i32,
    pub dim: i32,
    pub brightness: i32,
    pub contrast: i32,
    pub saturation: i32,
    pub blur: i32,
    pub mirror: bool,
    pub contain: bool,
    pub custom: bool,
    pub start: u32,
    pub end: u32,
    pub angle: i32,
    pub scale: i32,
    pub serif: bool,
    pub arial: bool,
    pub bold: bool,
    pub left: bool,
    pub right: bool,
    pub text_x: i32,
    pub text_y: i32,
    pub width: i32,
    pub leading: i32,
    pub ink: u32,
    pub shadow: i32,
    pub outline: i32,
    pub line: bool,
    pub rule_x: i32,
    pub rule_y: i32,
    pub rule_width: i32,
    pub thickness: i32,
    pub rule_color: u32,
    pub reference: bool,
    pub translation: bool,
    pub cite_x: i32,
    pub cite_y: i32,
    pub cite_size: i32,
    pub gold: u32,
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: 0,
            image: None,
            video: false,
            aspect: 16. / 9.,
            zoom: 100,
            pan_x: 50,
            pan_y: 50,
            dim: 55,
            brightness: 0,
            contrast: 100,
            saturation: 100,
            blur: 0,
            mirror: false,
            contain: false,
            custom: false,
            start: 0x111d32,
            end: 0x736344,
            angle: 145,
            scale: 100,
            serif: true,
            arial: false,
            bold: false,
            left: false,
            right: false,
            text_x: 50,
            text_y: 44,
            width: 84,
            leading: 128,
            ink: 0xffffff,
            shadow: 2,
            outline: 0,
            line: true,
            rule_x: 50,
            rule_y: 77,
            rule_width: 10,
            thickness: 3,
            rule_color: 0xf4cd88,
            reference: true,
            translation: true,
            cite_x: 50,
            cite_y: 85,
            cite_size: 42,
            gold: 0xffdfa8,
        }
    }
}
impl Look {
    pub fn reset_crop(&mut self) {
        self.zoom = 100;
        self.pan_x = 50;
        self.pan_y = 50;
        self.contain = false
    }
    pub fn crop(&self, w: f32, h: f32) -> (f32, f32, f32, f32) {
        let ar = self.aspect.clamp(0.01, 100.);
        let ratio = if self.contain {
            (w / ar).min(h)
        } else {
            (w / ar).max(h)
        } * self.zoom.clamp(100, 400) as f32
            / 100.;
        let iw = ratio * ar;
        let ih = ratio;
        (
            (w - iw) * self.pan_x as f32 / 100.,
            (h - ih) * self.pan_y as f32 / 100.,
            iw,
            ih,
        )
    }
}
#[derive(Clone, Default)]
pub struct Slide {
    pub title: String,
    pub body: String,
    pub look: Look,
    pub motion: Option<std::sync::Arc<RenderImage>>,
}
fn origin(total: f32, extent: f32, center: i32) -> f32 {
    (total * center as f32 / 100. - extent / 2.).clamp(0., (total - extent).max(0.))
}
impl Slide {
    pub fn frame(&self, width: Pixels, height: Pixels) -> Div {
        let l = &self.look;
        let empty = self.body.is_empty();
        let (a, b) = if empty {
            (0, 0)
        } else if l.custom {
            (l.start, l.end)
        } else {
            PALETTES[l.theme.min(PALETTES.len() - 1)]
        };
        let mut base = div()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(linear_gradient(
                l.angle as f32,
                linear_color_stop(rgb(a), 0.),
                linear_color_stop(rgb(b), 1.),
            ));
        if let Some(path) = &l.image {
            if empty {
                return base.child(
                    img(path.clone())
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(if l.contain {
                            ObjectFit::Contain
                        } else {
                            ObjectFit::Cover
                        }),
                );
            }
            let (x, y, w, h) = l.crop(width.into(), height.into());
            let image = if l.video || self.motion.is_some() {
                self.motion.clone().map(img)
            } else {
                Some(img(path.clone()))
            };
            if let Some(im) = image {
                base = base.child(
                    im.absolute()
                        .left(px(x))
                        .top(px(y))
                        .w(px(w))
                        .h(px(h))
                        .object_fit(ObjectFit::Cover),
                )
            }
            base = base.child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(rgba((l.dim.clamp(0, 95) * 255 / 100) as u32)),
            );
        }
        if empty {
            return base;
        }
        if l.line {
            let len = width * (l.rule_width as f32 / 100.);
            let thick = (height * (l.thickness as f32 / 1000.)).max(px(1.));
            base = base.child(
                div()
                    .absolute()
                    .left(px(origin(width.into(), len.into(), l.rule_x)))
                    .top(px(origin(height.into(), thick.into(), l.rule_y)))
                    .w(len)
                    .h(thick)
                    .bg(rgb(l.rule_color)),
            )
        }
        let body = self.body.clone();
        let title = self.title.clone();
        let look = l.clone();
        base.child(
            canvas(
                |_, _, _| (),
                move |bounds, _, w, cx| {
                    let l = &look;
                    let (reference, version) = title.rsplit_once("  ·  ").unwrap_or((&title, ""));
                    let caption = match (l.reference, l.translation) {
                        (true, true) => title.as_str(),
                        (true, false) => reference,
                        (false, true) => version,
                        _ => "",
                    };
                    for cite in [false, true] {
                        let content = if cite { caption } else { &body };
                        if content.is_empty() {
                            continue;
                        }
                        let text: SharedString = content.into();
                        let mut family = font(if cite {
                            "Segoe UI"
                        } else if l.arial {
                            "Arial"
                        } else if l.serif {
                            "Georgia"
                        } else {
                            "Segoe UI"
                        });
                        if cite || l.bold {
                            family.weight = FontWeight::SEMIBOLD;
                            if l.bold && !cite {
                                family.weight = FontWeight::BOLD
                            }
                        }
                        let mut run = TextRun {
                            len: text.len(),
                            font: family,
                            color: rgb(if cite { l.gold } else { l.ink }).into(),
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        };
                        let sw = f32::from(bounds.size.width);
                        let sh = f32::from(bounds.size.height);
                        let align = if cite {
                            TextAlign::Center
                        } else if l.left {
                            TextAlign::Left
                        } else if l.right {
                            TextAlign::Right
                        } else {
                            TextAlign::Center
                        };
                        let width = if cite {
                            sw * 0.96
                        } else {
                            sw * l.width.clamp(20, 100) as f32 / 100.
                        };
                        let mut fs = if cite {
                            sh * l.cite_size as f32 / 1000.
                        } else {
                            (sw / 20.).min(sh / 10.) * l.scale as f32 / 100.
                        };
                        let mut limit = if cite { sh * 0.25 } else { sh * 0.97 };
                        if !cite {
                            for (visible, y) in
                                [(l.line, l.rule_y), (!caption.is_empty(), l.cite_y)]
                            {
                                if visible && y > l.text_y + 20 {
                                    let max_bottom = (y - 3) as f32;
                                    let space = (max_bottom - l.text_y as f32) * 2.;
                                    limit = limit.min(sh * space.min(max_bottom) / 100.)
                                }
                            }
                        }
                        let leading = if cite { 1.25 } else { l.leading as f32 / 100. };
                        let mut height = 0.;
                        for _ in 0..42 {
                            let Ok(lines) = w.text_system().shape_text(
                                text.clone(),
                                px(fs),
                                std::slice::from_ref(&run),
                                Some(px(width)),
                                None,
                            ) else {
                                break;
                            };
                            height = lines
                                .iter()
                                .map(|line| f32::from(line.size(px(fs * leading)).height))
                                .sum();
                            if height <= limit || fs <= 1. {
                                break;
                            }
                            fs *= 0.92;
                        }
                        let (x, y) = if cite {
                            (l.cite_x, l.cite_y)
                        } else {
                            (l.text_x, l.text_y)
                        };
                        let left = if cite || (!l.left && !l.right && !content.contains('\n')) {
                            let measured = w.text_system().shape_line(
                                content.replace('\n', " ").into(),
                                px(fs),
                                std::slice::from_ref(&run),
                                None,
                            );
                            let length = f32::from(measured.width).min(width);
                            origin(sw, length, x) - (width - length) / 2.
                        } else {
                            origin(sw, width, x)
                        };
                        let top = origin(sh, height, y);
                        let at = bounds.origin + point(px(left), px(top));
                        let line_height = px(fs * leading);
                        let mut paint = |offset: Point<Pixels>, color: Hsla| {
                            run.color = color;
                            if let Ok(lines) = w.text_system().shape_text(
                                text.clone(),
                                px(fs),
                                std::slice::from_ref(&run),
                                Some(px(width)),
                                None,
                            ) {
                                let mut pos = at + offset;
                                for line in lines {
                                    let _ = line.paint(pos, line_height, align, None, w, cx);
                                    pos.y += line.size(line_height).height;
                                }
                            }
                        };
                        if l.shadow > 0 {
                            let d = px(sh * l.shadow as f32 / 1000.);
                            paint(point(d, d), rgba(0x000000aa).into())
                        }
                        if l.outline > 0 {
                            let d = px(sh * l.outline as f32 / 1000.);
                            for (x, y) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.)] {
                                paint(point(d * x, d * y), rgb(0).into())
                            }
                        }
                        paint(
                            point(px(0.), px(0.)),
                            rgb(if cite { l.gold } else { l.ink }).into(),
                        )
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full(),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::{Look, origin};
    #[test]
    fn anchors_and_crop() {
        let mut l = Look {
            aspect: 1.,
            ..Default::default()
        };
        assert_eq!(l.crop(1600., 900.), (0., -350., 1600., 1600.));
        l.contain = true;
        assert_eq!(l.crop(1600., 900.), (350., 0., 900., 900.));
        l.zoom = 200;
        l.pan_x = 100;
        assert_eq!(l.crop(1600., 900.), (-200., -450., 1800., 1800.));
        assert_eq!(origin(900., 200., 100), 700.);
    }
    #[test]
    fn legacy_and_roundtrip() {
        let l: Look = serde_json::from_str(r#"{"left":true,"scale":120}"#).unwrap();
        assert!(l.left && l.scale == 120 && l.cite_y == 85);
        assert!(serde_json::from_slice::<Look>(&serde_json::to_vec(&l).unwrap()).unwrap() == l);
    }
}
pub(super) struct Projection {
    pub slide: Slide,
    pub focus: FocusHandle,
    pub desk: WeakEntity<Desk>,
}
impl Render for Projection {
    fn render(&mut self, w: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let desk = self.desk.clone();
        div()
            .size_full()
            .track_focus(&self.focus)
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                let _ = desk.update(cx, |d, cx| {
                    match event.keystroke.key.as_str() {
                        "escape" | "f8" => d.stop(cx),
                        "space" => d.pause(),
                        "f6" => d.curtain(true, cx),
                        "f7" => d.curtain(false, cx),
                        _ => return,
                    }
                    cx.notify()
                });
            })
            .child(self.slide.surface(w))
    }
}
impl Slide {
    fn surface(&self, w: &Window) -> Div {
        let s = w.viewport_size();
        if *SIMULATION {
            let width = s.width.min(s.height * (16. / 9.));
            let height = width * (9. / 16.);
            return div()
                .size_full()
                .bg(rgb(0))
                .flex()
                .items_center()
                .justify_center()
                .child(div().w(width).h(height).child(self.frame(width, height)));
        }
        self.frame(s.width, s.height)
    }
}
impl Desk {
    pub fn curtain(&mut self, base: bool, cx: &mut Context<Self>) {
        if self.cover == Some(base) {
            self.restore(cx);
            return;
        }
        if self.cover.is_none() {
            self.held = self
                .live
                .map(|p| (p, self.time, self.actual.max(1), self.paused));
        }
        let held = self.held;
        self.stop(cx);
        self.held = held;
        self.cover = Some(base);
        let mut view = Slide::default();
        if base {
            view.look.contain = self.prefs.base_fit;
            view.look.image = self
                .prefs
                .base
                .clone()
                .or_else(|| Some(root().join("docs/assets/lumen-base-screen.png")))
        }
        self.open_slide(None, view, None, cx)
    }
    pub fn restore(&mut self, cx: &mut Context<Self>) {
        let held = self.held;
        self.stop(cx);
        if let Some((p, t, a, paused)) = held {
            self.present(p, a, cx);
            if matches!(p, Pick::Song(_)) {
                self.resume = Some((t, paused));
            }
        }
    }
}
