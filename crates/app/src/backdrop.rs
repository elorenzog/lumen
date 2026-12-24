use super::*;
use std::{
    collections::HashMap,
    io::Read,
    os::windows::process::CommandExt,
    process::{Command, Stdio},
    sync::Arc,
};
type Frame = Arc<RenderImage>;
pub struct Stream {
    rx: Receiver<Frame>,
    frame: Option<Frame>,
    failed: bool,
}
type Key = (PathBuf, bool, i32, i32, i32, i32, bool);
pub type Streams = HashMap<Key, Stream>;
impl Look {
    pub fn filtered(&self) -> bool {
        self.video
            || self.brightness != 0
            || self.contrast != 100
            || self.saturation != 100
            || self.blur != 0
            || self.mirror
    }
    fn key(&self) -> Option<Key> {
        if !self.filtered() {
            return None;
        }
        Some((
            self.image.clone()?,
            self.video,
            self.brightness,
            self.contrast,
            self.saturation,
            self.blur,
            self.mirror,
        ))
    }
}

fn tool(name: &str) -> PathBuf {
    let p = root().join("tools").join(name);
    if p.is_file() {
        p
    } else {
        root().join("src-tauri/tools").join(name)
    }
}
pub fn inspect(path: &std::path::Path, video: bool) -> Option<f32> {
    let (w, h) = if video {
        if !tool("ffmpeg.exe").is_file() {
            return None;
        }
        let out = Command::new(tool("ffprobe.exe"))
            .creation_flags(0x08000000)
            .args([
                "-v",
                "error",
                "-protocol_whitelist",
                "file",
                "-select_streams",
                "v:0",
                "-show_entries",
                "stream=width,height",
                "-of",
                "csv=p=0:s=x",
            ])
            .arg(path)
            .output()
            .ok()?;
        let s = String::from_utf8(out.stdout).ok()?;
        let (w, h) = s.trim().split_once('x')?;
        (w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)
    } else {
        image::image_dimensions(path).ok()?
    };
    (w > 0 && h > 0).then_some(w as f32 / h as f32)
}
impl Stream {
    pub fn current(&self) -> Option<Frame> {
        self.frame.clone()
    }
    fn start(
        (path, video, brightness, contrast, saturation, blur, mirror): Key,
        aspect: f32,
    ) -> Self {
        let (tx, rx) = mpsc::sync_channel(1);
        std::thread::spawn(move || {
            let ar = aspect.clamp(0.1, 10.);
            let height = if video {
                (960. / ar).min(720.)
            } else {
                (1920. / ar).min(1080.)
            } as u32;
            let width = (height as f32 * ar) as u32;
            let mut filter = if video {
                "fps=24,".to_string()
            } else {
                String::new()
            };
            filter.push_str(&format!(
                "scale={width}:{height},eq=brightness={}:contrast={}:saturation={}",
                brightness as f32 / 100.,
                contrast as f32 / 100.,
                saturation as f32 / 100.
            ));
            if mirror {
                filter.push_str(",hflip")
            }
            if blur > 0 {
                filter.push_str(&format!(",gblur=sigma={blur}"))
            }
            let Ok(mut child) = Command::new(tool("ffmpeg.exe"))
                .creation_flags(0x08000000)
                .args([
                    "-v",
                    "error",
                    "-nostdin",
                    "-stream_loop",
                    if video { "-1" } else { "0" },
                    "-protocol_whitelist",
                    "file",
                    "-i",
                ])
                .arg(path)
                .args([
                    "-an", "-vf", &filter, "-pix_fmt", "bgra", "-f", "rawvideo", "pipe:1",
                ])
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .stdout(Stdio::piped())
                .spawn()
            else {
                return;
            };
            let mut pipe = child.stdout.take().unwrap();
            loop {
                let mut pixels = vec![0; width as usize * height as usize * 4];
                if pipe.read_exact(&mut pixels).is_err() {
                    break;
                }
                let frame =
                    image::Frame::new(image::RgbaImage::from_raw(width, height, pixels).unwrap());
                if tx.send(Arc::new(RenderImage::new(vec![frame]))).is_err() || !video {
                    break;
                }
            }
            drop(pipe);
            let _ = child.kill();
            let _ = child.wait();
        });
        Self {
            rx,
            frame: None,
            failed: false,
        }
    }
}
impl Desk {
    pub fn video_frame(&self, l: &Look) -> Option<Frame> {
        self.streams.get(&l.key()?)?.frame.clone()
    }
    pub fn update_backgrounds(&mut self, cx: &mut Context<Self>) {
        let draft = self
            .editor
            .as_ref()
            .map(|e| &e.look)
            .or_else(|| (!self.music).then_some(&self.prefs.style));
        let live = self
            .output
            .as_ref()
            .filter(|_| matches!(self.live, Some(Pick::Text(..))))
            .map(|s| &s.look);
        let adjusting = self.editor.as_ref().is_some_and(|e| e.adjusting_filters());
        let mut paths = [draft, live]
            .into_iter()
            .flatten()
            .filter_map(|l| Some((l.key()?, l.aspect)))
            .collect::<Vec<_>>();
        paths.dedup_by(|a, b| a.0 == b.0);
        if adjusting {
            paths.retain(|(p, _)| {
                self.streams.contains_key(p) || live.and_then(Look::key).as_ref() == Some(p)
            });
        }
        self.streams.retain(|path, s| {
            if adjusting && draft.is_some_and(|l| l.image.as_ref() == Some(&path.0)) {
                return true;
            }
            if paths.iter().any(|(p, _)| p == path) {
                return true;
            }
            if let Some(frame) = s.frame.take() {
                cx.drop_image(frame, None)
            }
            false
        });
        for (path, aspect) in paths {
            let s = self
                .streams
                .entry(path.clone())
                .or_insert_with(|| Stream::start(path.clone(), aspect));
            match s.rx.try_recv() {
                Ok(frame) => {
                    if let Some(old) = s.frame.replace(frame.clone()) {
                        cx.drop_image(old, None)
                    }
                    if let Some(out) = self.output.as_mut()
                        && out.look.key().as_ref() == Some(&path)
                        && let Some(screen) = self.screen
                    {
                        out.motion = Some(frame.clone());
                        let _ = screen.update(cx, |v, _, cx| {
                            v.slide.motion = Some(frame);
                            cx.notify()
                        });
                    }
                    cx.notify()
                }
                Err(mpsc::TryRecvError::Disconnected)
                    if !s.failed && (path.1 || s.frame.is_none()) =>
                {
                    s.failed = true;
                    self.status = "No se pudo procesar el fondo".into();
                    cx.notify()
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, Stream, inspect, root};
    #[test]
    #[ignore = "Necesita los recursos locales y FFmpeg"]
    fn local_media() {
        for (file, video) in [
            ("docs/assets/lumen-base-screen.png", false),
            ("resources/local-media/479.mkv", true),
        ] {
            let path = root().join(file);
            let ratio = inspect(&path, video).unwrap();
            let stream = Stream::start((path, video, 20, 120, 75, 3, true), ratio);
            for _ in 0..if video { 4 } else { 1 } {
                let frame = stream.rx.recv_timeout(Duration::from_secs(10)).unwrap();
                assert!(!frame.as_bytes(0).unwrap().is_empty())
            }
        }
    }
}
