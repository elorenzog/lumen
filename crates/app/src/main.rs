#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use gpui::{prelude::*, *};
use lumen_core::{Bible, Hymn, book, fold, hymns};
use lumen_video::{Control, Event, Player};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    time::Duration,
};
mod backdrop;
mod library;
mod projection;
mod remote;
mod remote_api;
mod ui;
mod updates;
use library::*;
use projection::*;
const PAGE: usize = 14;
static SIMULATION: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::args().any(|a| a == "--simulate"));
fn output_bounds(area: Bounds<Pixels>, simulation: bool) -> WindowBounds {
    if simulation {
        WindowBounds::Windowed(rehearsal_windows(area).1)
    } else {
        WindowBounds::Fullscreen(area)
    }
}
fn rehearsal_windows(area: Bounds<Pixels>) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let w = f32::from(area.size.width);
    let h = f32::from(area.size.height);
    let console = (w * 0.56).max(980.).min(w);
    let output = (w - console - 32.)
        .max(360.)
        .min(w - 24.)
        .min((h - 125.) * 16. / 9.);
    let left = Bounds::new(
        area.origin + point(px(4.), px(6.)),
        size(px(console), px((h - 75.).max(650.))),
    );
    let right = Bounds::new(
        area.origin
            + point(
                px(w - output - 12.),
                px(((h - output * 9. / 16.) / 2. - 42.).max(0.)),
            ),
        size(px(output), px(output * 9. / 16. + 32.)),
    );
    (left, right)
}
#[cfg(test)]
mod rehearsal_tests {
    use super::{Bounds, point, px, rehearsal_windows, size};
    #[test]
    fn projection_uses_entire_designated_display() {
        for (x, y, width, height) in [
            (0., 0., 1920., 1080.),
            (-1280., -120., 1280., 1024.),
            (1920., 0., 2560., 1440.),
        ] {
            let area = Bounds::new(point(px(x), px(y)), size(px(width), px(height)));
            assert!(
                matches!(super::output_bounds(area,false),super::WindowBounds::Fullscreen(bounds) if bounds==area)
            );
            assert!(
                matches!(super::output_bounds(area,true),super::WindowBounds::Windowed(bounds) if bounds==rehearsal_windows(area).1)
            );
        }
    }
    #[test]
    fn separate_on_full_hd() {
        let area = Bounds::new(point(px(0.), px(0.)), size(px(1920.), px(1080.)));
        let (a, b) = rehearsal_windows(area);
        assert!(a.origin.x + a.size.width < b.origin.x);
        assert!(b.origin.x + b.size.width <= area.size.width);
        assert!(b.origin.y + b.size.height <= area.size.height);
    }
}

fn root() -> PathBuf {
    if let Ok(p) = std::env::current_exe() {
        if let Some(dir) = p
            .parent()
            .filter(|d| d.join("resources/rv1909.json").exists())
        {
            return dir.into();
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_owned()
}
enum Loaded {
    Bible(Bible),
    Songs(Vec<Hymn>),
    Failure(String),
}
fn media_config() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let portable = root().join(".lumen-local");
        if portable.is_dir() {
            return portable;
        }
        if let Some(dir) =
            std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("LUMEN-GPUI"))
        {
            if std::fs::create_dir_all(&dir).is_ok() {
                return dir;
            }
        }
        portable
    })
    .join("himnario.txt")
}
fn load() -> Receiver<Loaded> {
    let start = std::time::Instant::now();
    let (tx, rx) = mpsc::channel();
    let media = tx.clone();
    std::thread::spawn(move || {
        let dir = std::env::var_os("LUMEN_HIMNARIO")
            .map(PathBuf::from)
            .or_else(|| {
                std::fs::read_to_string(media_config())
                    .ok()
                    .map(PathBuf::from)
                    .filter(|p| p.is_dir())
            })
            .or_else(|| {
                [
                    root().join("Himnario"),
                    PathBuf::from(r"D:\Himnario"),
                    PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default())
                        .join("Documents/Himnario"),
                ]
                .into_iter()
                .find(|d| d.is_dir())
            })
            .unwrap_or_else(|| root().join("Himnario"));
        let _ = media.send(Loaded::Songs(hymns(
            &dir,
            &root().join("resources/local-media"),
        )));
    });
    std::thread::spawn(move || {
        let mut paths = vec![
            root().join("resources/rv1909.json"),
            root().join("resources/bll.json"),
        ];
        let local = root().join("Biblias-para-importar");
        paths.extend(
            std::fs::read_dir(local)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.extension().is_some_and(|e| e == "json")
                        && !matches!(
                            p.file_name().and_then(|s| s.to_str()),
                            Some("catalog.json" | "rv1909.json" | "spa_bll.json")
                        )
                }),
        );
        paths.extend(Preferences::load().imports);
        for path in paths {
            let msg = match Bible::read(&path) {
                Ok(mut b) => {
                    b.index();
                    eprintln!("{} ready in {:?}", b.abbreviation, start.elapsed());
                    Loaded::Bible(b)
                }
                Err(e) => Loaded::Failure(format!("{} · {e}", path.display())),
            };
            if tx.send(msg).is_err() {
                break;
            }
        }
    });
    rx
}
#[derive(Clone, Copy, PartialEq)]
enum Pick {
    Text(usize, usize, usize),
    Song(usize),
}
enum Removed {
    Program(usize, Pick, String),
    History(usize, Entry, String),
    Favorite(usize, Entry),
}
fn dated_line(line: &str) -> (&str, &str) {
    line.split_once("\t@").unwrap_or((line, ""))
}
#[cfg(test)]
mod program_tests {
    #[test]
    fn accepts_legacy_and_dated_items() {
        let original = "B\tRV1909\t1\t1\t1\t1";
        assert_eq!(super::dated_line(original), (original, ""));
        let now = super::stamp();
        assert!(!now.is_empty());
        assert_eq!(
            super::dated_line(&format!("H\t12\t@{now}")),
            ("H\t12", now.as_str())
        );
    }
}
fn stamp() -> String {
    jiff::Zoned::now().strftime("%d/%m/%Y · %H:%M").to_string()
}
struct Desk {
    reviewed: usize,
    durations: bool,
    removed: Option<Removed>,
    added: Vec<String>,
    guide: usize,
    welcome_preview: bool,
    checks: Vec<(usize, Option<u64>)>,
    checking: bool,
    check_id: u64,
    editor: Option<ui::Editor>,
    streams: backdrop::Streams,
    remote: Option<remote::Remote>,
    prefs: Preferences,
    updates: updates::Updates,
    section: usize,
    settings_tab: usize,
    hide_monitor: bool,
    selector: u8,
    library_filter: ui::LibraryFilter,
    compare: Option<usize>,
    cover: Option<bool>,
    held: Option<(Pick, i64, i32, bool)>,
    resume: Option<(i64, bool)>,
    output: Option<Slide>,
    checked_video: Option<PathBuf>,
    track_gap: Option<u64>,
    automatic: bool,
    scroll: ScrollHandle,
    focus: FocusHandle,
    rx: Receiver<Loaded>,
    bibles: Vec<Bible>,
    songs: Vec<Hymn>,
    linked: usize,
    bible: usize,
    verse: usize,
    span: usize,
    song: usize,
    music: bool,
    query: String,
    hits: Vec<usize>,
    page: usize,
    generation: u64,
    screen: Option<WindowHandle<Projection>>,
    display: usize,
    active_display: Option<DisplayId>,
    live: Option<Pick>,
    player: Option<Player>,
    paused: bool,
    track: i32,
    volume: i32,
    scrub: Option<ui::Scrub>,
    audible_volume: i32,
    time: i64,
    length: i64,
    actual: i32,
    status: String,

    queue: Vec<Pick>,
    smoke: bool,
    start_rehearsal: bool,
}
impl Desk {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let prefs = Preferences::load();
        let displays = cx.displays();
        let target = prefs
            .display
            .filter(|i| *i < displays.len())
            .unwrap_or_else(|| {
                let current = w.display(cx).map(|x| x.id());
                displays
                    .iter()
                    .position(|d| Some(d.id()) != current)
                    .unwrap_or(0)
            });
        let focus = cx.focus_handle();
        focus.focus(w, cx);
        cx.spawn(async move |this, cx| {
            let mut video = false;
            let mut last = std::time::Instant::now();
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(if video { 41 } else { 150 }))
                    .await;
                if this
                    .update(cx, |d, cx| {
                        if last.elapsed() >= Duration::from_millis(140) {
                            d.tick(cx);
                            last = std::time::Instant::now()
                        }
                        d.update_backgrounds(cx);
                        video = d.streams.keys().any(|k| k.1)
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        let open_hymns = prefs.open_hymns && !*SIMULATION;
        let update_failed = std::env::args().any(|a| a == "--update-failed");
        let start_remote = std::env::args().any(|a| a == "--remote");
        let mut status = String::new();
        let remote = if *SIMULATION && std::env::args().any(|s| s == "--test-console") {
            remote::Remote::rehearsal().ok()
        } else if start_remote {
            remote::Remote::start()
                .map_err(|e| status = e.to_string())
                .ok()
        } else {
            None
        };
        Self {
            remote,
            editor: None,
            streams: Default::default(),
            prefs,
            updates: Default::default(),
            settings_tab: if update_failed { 5 } else { 0 },
            hide_monitor: false,
            section: if update_failed {
                6
            } else if start_remote {
                5
            } else {
                0
            },
            selector: 0,
            library_filter: Default::default(),
            compare: None,
            cover: None,
            held: None,
            resume: None,
            output: None,
            automatic: false,
            checked_video: None,
            track_gap: None,
            scroll: ScrollHandle::new(),
            focus,
            rx: load(),
            bibles: vec![],
            songs: vec![],
            linked: 0,
            bible: 0,
            verse: 0,
            span: 1,
            song: 0,
            music: open_hymns,
            query: String::new(),
            hits: vec![],
            page: 0,
            generation: 0,
            checks: vec![],
            reviewed: 0,
            durations: false,
            removed: None,
            added: vec![],
            guide: 0,
            welcome_preview: false,
            checking: false,
            check_id: 0,
            active_display: None,
            screen: None,
            display: if *SIMULATION { 0 } else { target },
            live: None,
            player: None,
            paused: false,
            track: 1,
            volume: if *SIMULATION { 0 } else { 80 },
            start_rehearsal: *SIMULATION,
            scrub: None,
            audible_volume: 70,
            time: 0,
            length: 0,
            actual: 0,
            status,

            queue: vec![],
            smoke: std::env::args().any(|s| s == "--smoke"),
        }
    }
    fn tick(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.active_display
            && cx.displays().get(self.display).map(|s| s.id()) != Some(id)
        {
            self.stop(cx);
            self.status = "Pantalla desconectada. Selecciona la salida nuevamente.".into();
            cx.notify()
        }
        self.remote_tick(cx);
        self.update_tick(cx);
        if self
            .screen
            .is_some_and(|s| !cx.windows().iter().any(|w| w.window_id() == s.window_id()))
        {
            self.screen = None;
            self.stop(cx);
            cx.notify()
        }
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Loaded::Bible(b) => {
                    if !self.bibles.iter().any(|x| x.abbreviation == b.abbreviation) {
                        eprintln!("{} {}", b.abbreviation, b.verses.len());
                        self.bibles.push(b)
                    }
                }
                Loaded::Songs(s) => {
                    self.set_songs(s);
                    eprintln!("MKV {}", self.linked);
                }
                Loaded::Failure(e) => {
                    eprintln!("{e}");
                    self.status = e
                }
            }
            if self.hits.is_empty() {
                self.filter()
            }
            cx.notify()
        }
        if self.start_rehearsal && !self.smoke && !self.bibles.is_empty() {
            self.start_rehearsal = false;
            if self.generation == 0 {
                let i = self.bibles[0].locate(43, 3, 16).unwrap_or(0);
                self.choose(Pick::Text(0, i, 1));
                self.project(cx);
            }
        }
        let selected = self.songs.get(self.song).and_then(|h| h.path.as_ref());
        if self.music && self.checked_video.as_ref() != selected {
            self.checked_video = selected.cloned();
            self.track_gap = None;
            if let Some(path) = selected.cloned() {
                cx.spawn(async move |this, cx| {
                    let (path, gap) = cx
                        .background_executor()
                        .spawn(async move {
                            let gap = lumen_core::short_instrumental(&path);
                            (path, gap)
                        })
                        .await;
                    let _ = this.update(cx, |d, cx| {
                        if d.checked_video.as_ref() == Some(&path) {
                            d.track_gap = gap;
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            cx.notify();
        }
        if self.smoke
            && self.live.is_none()
            && self.status.is_empty()
            && !self.songs.is_empty()
            && !self.bibles.is_empty()
        {
            self.volume = 0;
            let n = std::env::args()
                .skip_while(|a| a != "--smoke")
                .nth(1)
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|i| (1..=self.songs.len()).contains(i))
                .unwrap_or(1);
            eprintln!("SMOKE {n} {:?}", self.songs[n - 1].path);
            self.choose(Pick::Song(n - 1));
            self.project(cx);
        }
        while let Some(event) = self.player.as_ref().and_then(|p| p.events.try_recv().ok()) {
            match event {
                Event::Playing(t, l, a) => {
                    self.time = t;
                    self.length = l;
                    self.actual = a;
                    if let Some((position, paused)) = self.resume.take() {
                        self.send(Control::Seek(position));
                        self.paused = paused;
                        self.send(Control::Pause(paused));
                        self.send(Control::Volume(self.volume));
                    }
                    if self.smoke && t > 1000 && self.track == 1 && a == 1 {
                        if let Some(screen) = self.screen {
                            let expected = self.active_display;
                            let _ = screen.update(cx, |_, w, cx| {
                                let actual = w.display(cx);
                                eprintln!(
                                    "SALIDA fullscreen={} destino={} viewport={:?} monitor={:?}",
                                    w.is_fullscreen(),
                                    actual.as_ref().map(|d| d.id()) == expected,
                                    w.viewport_size(),
                                    actual.map(|d| d.bounds().size)
                                );
                            });
                        }
                        eprintln!("VIDEO {t}/{l} TRACK 1");
                        self.change_track(2)
                    }
                    if self.smoke && t > 2500 && a == 2 {
                        eprintln!("VIDEO {t}/{l} TRACK 2");
                        self.stop(cx);
                        self.choose(Pick::Text(
                            0,
                            self.bibles[0].locate(43, 3, 16).unwrap_or(0),
                            1,
                        ));
                        self.project(cx);
                    }
                }
                Event::Error(e) => {
                    self.stop(cx);
                    self.status = e.clone();
                    eprintln!("{e}")
                }
                Event::Ended => self.stop(cx),
            }
            cx.notify()
        }
    }
    fn pick(&self) -> Pick {
        if self.music {
            Pick::Song(self.song)
        } else {
            Pick::Text(self.bible, self.verse, self.span)
        }
    }
    fn slide(&self, p: Pick) -> Slide {
        let look = if matches!(p, Pick::Song(_)) {
            Look::default()
        } else {
            self.prefs.style.clone()
        };
        match p {
            Pick::Text(b, v, span) => self
                .bibles
                .get(b)
                .map(|b| {
                    let x = &b.verses[v];
                    let verses = &b.verses[v..v + span];
                    let end = if span > 1 {
                        format!("–{}", verses[span - 1].verse)
                    } else {
                        String::new()
                    };
                    Slide {
                        motion: self.video_frame(&look),
                        title: format!("{}{end}  ·  {}", x.reference(), b.abbreviation),
                        body: verses
                            .iter()
                            .map(|v| v.text.as_str())
                            .collect::<Vec<_>>()
                            .join(" "),
                        look,
                    }
                })
                .unwrap_or_default(),
            Pick::Song(i) => self
                .songs
                .get(i)
                .map(|h| Slide {
                    motion: None,
                    title: format!("Himno {:03}", i + 1),
                    body: h.title.clone(),
                    look,
                })
                .unwrap_or_default(),
        }
    }
    fn stop(&mut self, cx: &mut Context<Self>) {
        self.active_display = None;
        self.cover = None;
        self.held = None;
        self.output = None;
        self.resume = None;
        self.generation += 1;
        let worker = self.player.take().map(Player::shutdown);
        self.live = None;
        self.paused = false;
        self.scrub = None;
        self.time = 0;
        self.length = 0;
        self.actual = 0;
        self.status.clear();
        if let Some(s) = self.screen.take() {
            // Keep the HWND alive until VLC releases its output surface.
            cx.spawn(async move |_, cx| {
                if let Some(worker) = worker {
                    cx.background_executor()
                        .spawn(async move {
                            let _ = worker.join();
                        })
                        .await;
                }
                let _ = s.update(cx, |_, w, _| w.remove_window());
            })
            .detach();
        }
    }
    fn project(&mut self, cx: &mut Context<Self>) {
        self.present(self.pick(), self.track, cx)
    }
    fn present(&mut self, next: Pick, track: i32, cx: &mut Context<Self>) {
        let slide = self.slide(next);
        if slide.body.is_empty() {
            return;
        }
        let video = if let Pick::Song(i) = next {
            let Some(path) = self.songs[i].path.clone().filter(|p| p.is_file()) else {
                self.status = "Video no encontrado".into();
                return;
            };
            Some(path)
        } else {
            None
        };
        if self.player.is_none() && video.is_none() {
            if let Some(s) = self.screen {
                if s.update(cx, |v, _, cx| {
                    v.slide = slide.clone();
                    cx.notify()
                })
                .is_ok()
                {
                    self.live = Some(next);
                    self.output = Some(slide.clone());
                    self.cover = None;
                    self.held = None;
                    self.remember(next);
                    self.status.clear();
                    return;
                }
            }
        }
        self.stop(cx);
        self.open_slide(Some(next), slide, video.map(|p| (p, track)), cx)
    }
    fn open_slide(
        &mut self,
        next: Option<Pick>,
        slide: Slide,
        video: Option<(PathBuf, i32)>,
        cx: &mut Context<Self>,
    ) {
        let displays = cx.displays();
        let Some(display) = displays.get(self.display) else {
            self.cover = None;
            self.status = "Elige una pantalla disponible".into();
            return;
        };
        let active_id = display.id();
        let bounds = output_bounds(display.bounds(), *SIMULATION);
        let desk = cx.weak_entity();
        let preview = slide.clone();
        let view = if video.is_some() {
            Slide::default()
        } else {
            slide
        };
        let result = cx.open_window(
            WindowOptions {
                display_id: Some(display.id()),
                window_bounds: Some(bounds),
                focus: displays.len() == 1 && !self.smoke && !*SIMULATION,
                titlebar: Some(TitlebarOptions {
                    title: Some(
                        if *SIMULATION {
                            "Lumen · Pantalla externa simulada 16:9"
                        } else {
                            "Lumen · Proyección"
                        }
                        .into(),
                    ),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |w, cx| {
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    focus.focus(w, cx);
                    Projection {
                        slide: view,
                        focus,
                        desk,
                    }
                })
            },
        );
        let generation = self.generation;
        self.status = "Abriendo pantalla…".into();
        cx.spawn(async move |this, cx| {
            let result = result.await;
            let _ = this.update(cx, move |desk, cx| {
                if generation != desk.generation {
                    if let Ok(s) = result {
                        let _ = s.update(cx, |_, w, _| w.remove_window());
                    }
                    return;
                }
                desk.status.clear();
                cx.notify();
                match result {
                    Err(e) => {
                        desk.cover = None;
                        desk.status = e.to_string()
                    }
                    Ok(s) => {
                        if cx.displays().get(desk.display).map(|d| d.id()) != Some(active_id) {
                            let _ = s.update(cx, |_, w, _| w.remove_window());
                            desk.stop(cx);
                            desk.status =
                                "La pantalla cambió. Vuelve a seleccionar la salida.".into();
                            return;
                        }
                        desk.active_display = Some(active_id);
                        desk.screen = Some(s);
                        desk.live = next;
                        desk.output = Some(preview.clone());
                        if let Some(p) = next {
                            desk.remember(p)
                        }
                        if desk.smoke && video.is_none() {
                            eprintln!("PROJECTION {}", preview.title);
                            desk.start_rehearsal = false;
                            desk.smoke = false;
                        }
                        if let Some((path, track)) = video {
                            let id = s
                                .update(cx, |_, w, _| {
                                    match HasWindowHandle::window_handle(w).ok()?.as_raw() {
                                        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
                                        _ => None,
                                    }
                                })
                                .ok()
                                .flatten();
                            let Some(hwnd) = id else {
                                desk.stop(cx);
                                desk.status = "Ventana de video no disponible".into();
                                return;
                            };
                            let vlc = [
                                root().join("tools/vlc/libvlc.dll"),
                                root().join("src-tauri/tools/vlc/libvlc.dll"),
                            ]
                            .into_iter()
                            .find(|p| p.exists());
                            let Some(vlc) = vlc else {
                                desk.stop(cx);
                                desk.status = "No se encontró LibVLC 3".into();
                                return;
                            };
                            desk.player = Some(Player::open(
                                hwnd,
                                path,
                                vlc,
                                track,
                                if desk.resume.is_some() {
                                    0
                                } else {
                                    desk.volume
                                },
                            ));
                        }
                    }
                }
            });
        })
        .detach();
    }
    fn send(&self, c: Control) {
        if let Some(p) = &self.player {
            let _ = p.commands.send(c);
        }
    }
    fn change_track(&mut self, n: i32) {
        self.track = n;
        if self.live == Some(self.pick()) {
            self.send(Control::Track(n))
        }
    }
    fn choose(&mut self, p: Pick) {
        self.selector = 0;
        self.library_filter.blur();
        self.music = matches!(p, Pick::Song(_));
        match p {
            Pick::Song(i) => {
                if self.song != i {
                    self.track_gap = None;
                    self.checked_video = None;
                }
                self.song = i;
            }
            Pick::Text(b, i, span) => {
                if self.compare == Some(b) {
                    self.compare = None;
                }
                self.bible = b;
                self.span = span;
                self.verse = i
            }
        }
        self.query.clear();

        self.filter();
        let position = self
            .hits
            .iter()
            .position(|i| *i == if self.music { self.song } else { self.verse })
            .unwrap_or(0);
        self.page = position / PAGE;
        self.scroll.scroll_to_item(position % PAGE);
    }
    fn program(&mut self, save: bool) {
        let file = media_config().with_file_name("programa.txt");
        if save {
            let mut lines = String::new();
            for (idx, pick) in self.queue.iter().enumerate() {
                match *pick {
                    Pick::Song(i) => lines.push_str(&format!("H\t{}\n", i + 1)),
                    Pick::Text(b, i, span) => {
                        let v = &self.bibles[b].verses[i];
                        lines.push_str(&format!(
                            "B\t{}\t{}\t{}\t{}\t{span}\n",
                            self.bibles[b].abbreviation, v.book, v.chapter, v.verse
                        ));
                    }
                }
                if let Some(date) = self.added.get(idx).filter(|s| !s.is_empty()) {
                    lines.pop();
                    lines.push_str(&format!("\t@{date}\n"));
                }
            }
            self.status = match std::fs::create_dir_all(file.parent().unwrap())
                .and_then(|_| std::fs::write(file, lines))
            {
                Ok(()) => "Programa guardado".into(),
                Err(e) => format!("No se pudo guardar: {e}"),
            };
            return;
        }
        let Ok(data) = std::fs::read_to_string(file) else {
            self.status = "No hay un programa guardado".into();
            return;
        };
        let queue: Option<Vec<Pick>> = data
            .lines()
            .map(|line| {
                let parts = dated_line(line).0.split('\t').collect::<Vec<_>>();
                match parts.as_slice() {
                    ["H", n] => n
                        .parse::<usize>()
                        .ok()?
                        .checked_sub(1)
                        .filter(|i| *i < self.songs.len())
                        .map(Pick::Song),
                    ["B", version, b, c, v, rest @ ..] => {
                        let span = rest.first().unwrap_or(&"1").parse::<usize>().ok()?;
                        let id = self
                            .bibles
                            .iter()
                            .position(|x| x.abbreviation == *version)?;
                        self.bibles[id]
                            .locate(b.parse().ok()?, c.parse().ok()?, v.parse().ok()?)
                            .filter(|&i| self.bibles[id].valid_span(i, span))
                            .map(|i| Pick::Text(id, i, span))
                    }
                    _ => None,
                }
            })
            .collect();
        if let Some(items) = queue {
            self.added = data
                .lines()
                .map(|l| dated_line(l).1.chars().take(24).collect())
                .collect();
            self.removed = None;
            self.queue = items;
            self.status = "Programa recuperado".into()
        } else {
            self.status = "Faltan contenidos del programa. Verifica las versiones cargadas.".into()
        }
    }
    fn range_hit(&self) -> Option<(usize, usize)> {
        if self.music {
            return None;
        }
        let (start, end) = self.query.trim().rsplit_once(['-', '–'])?;
        let end = end.trim().parse::<u16>().ok()?;
        let bible = self.bibles.get(self.bible)?;
        let i = if let Ok(v) = start.trim().parse::<u16>() {
            let cursor = bible.verses.get(self.verse)?;
            bible.locate(cursor.book, cursor.chapter, v)?
        } else if start.contains(':') {
            *bible.search(start.trim()).first()?
        } else {
            return None;
        };
        let v = &bible.verses[i];
        let last = bible.locate(v.book, v.chapter, end)?;
        let count = last.checked_sub(i)? + 1;
        bible.valid_span(i, count).then_some((i, count))
    }
    fn filter(&mut self) {
        self.scroll.scroll_to_item(0);
        let q = fold(self.query.trim());
        self.hits = if let Some((i, n)) = self.range_hit() {
            (i..i + n).collect()
        } else if self.music {
            self.songs
                .iter()
                .enumerate()
                .filter_map(|(i, h)| {
                    (q.is_empty() || q.parse::<usize>().ok() == Some(i + 1) || h.keys.contains(&q))
                        .then_some(i)
                })
                .collect()
        } else if let Some(b) = self.bibles.get(self.bible) {
            if q.is_empty() {
                let x = &b.verses[self.verse];
                let start = b.chapters[&(x.book, x.chapter)];
                (start..b.verses.len())
                    .take_while(|i| {
                        let y = &b.verses[*i];
                        (y.book, y.chapter) == (x.book, x.chapter)
                    })
                    .collect()
            } else if let Ok(number) = q.parse::<u16>() {
                let current = &b.verses[self.verse];
                b.locate(current.book, current.chapter, number)
                    .into_iter()
                    .collect()
            } else {
                b.search(&q)
            }
        } else {
            vec![]
        };
        self.page = 0;
    }
}
fn main() {
    // SAFETY: Set the plugin search path on Windows before starting GPUI or any workers.
    for base in ["tools/vlc", "src-tauri/tools/vlc"] {
        let plugins = root().join(base.replace('/', r"\")).join("plugins");
        if plugins.is_dir() {
            unsafe { std::env::set_var("VLC_PLUGIN_PATH", plugins) };
            break;
        }
    }
    gpui_platform::application().run(|cx| {
        let console = if *SIMULATION {
            cx.displays()
                .first()
                .map(|d| WindowBounds::Windowed(rehearsal_windows(d.bounds()).0))
        } else {
            None
        };
        let main = cx.open_window(
            WindowOptions {
                window_min_size: Some(size(px(980.), px(650.))),
                window_bounds: console.or_else(|| {
                    Some(WindowBounds::Maximized(Bounds::centered(
                        None,
                        size(px(1240.), px(800.)),
                        cx,
                    )))
                }),
                titlebar: Some(TitlebarOptions {
                    title: Some("Lumen".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |w, cx| cx.new(|cx| Desk::new(w, cx)),
        );
        cx.spawn(async move |cx| {
            let main = main.await.expect("Ventana de Lumen");
            cx.update(|cx| {
                cx.on_window_closed(move |cx, id| {
                    if id == main.window_id() {
                        cx.quit();
                        return;
                    }
                })
                .detach();
                cx.activate(true);
            });
        })
        .detach();
    });
}
