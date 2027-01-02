use super::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub enum Entry {
    Hymn(usize),
    Verse(String, u8, u16, u16, usize),
}
impl Entry {
    pub fn resolve(&self, d: &Desk) -> Option<Pick> {
        match self {
            Entry::Hymn(n) => n
                .checked_sub(1)
                .filter(|&i| i < d.songs.len())
                .map(Pick::Song),
            Entry::Verse(version, b, c, v, n) => {
                let id = d.bibles.iter().position(|x| &x.abbreviation == version)?;
                let start = d.bibles[id].locate(*b, *c, *v)?;
                d.bibles[id]
                    .valid_span(start, *n)
                    .then_some(Pick::Text(id, start, *n))
            }
        }
    }
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub manual_updates: bool,
    pub favorites: Vec<Entry>,
    pub history: Vec<Entry>,
    pub history_dates: Vec<String>,
    pub imports: Vec<PathBuf>,
    pub style: Look,
    pub dark: u8,
    pub open_hymns: bool,
    pub zoom: i32,
    pub base_fit: bool,
    pub extra_videos: std::collections::BTreeMap<usize, PathBuf>,
    pub song_names: std::collections::BTreeMap<usize, String>,
    pub themes: Vec<(String, Look)>,
    pub base: Option<PathBuf>,
    pub display: Option<usize>,
}
impl Preferences {
    pub fn load() -> Self {
        let mut prefs: Self = std::fs::read(media_config().with_file_name("consola.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_else(|| Self {
                dark: 2,
                ..Self::default()
            });
        prefs
            .history_dates
            .resize(prefs.history.len(), String::new());
        prefs.style.scale = prefs.style.scale.clamp(25, 200);
        if let Some(path) = prefs.style.image.as_ref().filter(|_| !prefs.style.video)
            && let Some(ar) = backdrop::inspect(path, false)
        {
            prefs.style.aspect = ar
        }
        prefs
    }
}
impl Desk {
    pub fn save(&mut self) {
        if self.smoke {
            return;
        }
        let path = media_config().with_file_name("consola.json");
        if let Err(e) = std::fs::create_dir_all(path.parent().unwrap()).and_then(|_| {
            let temp = path.with_extension(format!("{}.tmp", std::process::id()));
            std::fs::write(&temp, serde_json::to_vec(&self.prefs)?)?;
            std::fs::rename(temp, path)
        }) {
            self.status = format!("No se guardaron tus ajustes: {e}")
        }
    }
    pub fn entry(&self, p: Pick) -> Option<Entry> {
        Some(match p {
            Pick::Song(i) => {
                self.songs.get(i)?;
                Entry::Hymn(i + 1)
            }
            Pick::Text(b, i, n) => {
                let t = self.bibles.get(b)?;
                let v = t.verses.get(i)?;
                Entry::Verse(t.abbreviation.clone(), v.book, v.chapter, v.verse, n)
            }
        })
    }
    pub fn favorite(&mut self, p: Pick) {
        if let Some(item) = self.entry(p) {
            if let Some(i) = self.prefs.favorites.iter().position(|x| x == &item) {
                self.removed = Some(Removed::Favorite(i, self.prefs.favorites.remove(i)));
            } else {
                if matches!(&self.removed, Some(Removed::Favorite(_,p)) if *p==item) {
                    self.removed = None;
                }
                self.prefs.favorites.insert(0, item)
            }
            self.save()
        }
    }
    pub fn remember(&mut self, p: Pick) {
        if self.smoke || *SIMULATION {
            return;
        }
        if let Some(item) = self.entry(p) {
            if let Some(i) = self.prefs.history.iter().position(|x| x == &item) {
                self.prefs.history.remove(i);
                self.prefs.history_dates.remove(i);
            }
            self.prefs.history_dates.insert(0, stamp());
            self.prefs.history_dates.truncate(50);
            self.prefs.history.insert(0, item);
            self.prefs.history.truncate(50);
            self.save()
        }
    }
    pub fn import_bible(&mut self, cx: &mut Context<Self>) {
        self.section = 6;
        self.settings_tab = 1;
        self.selector = 0;
        self.library_filter.blur();
        cx.notify()
    }
    pub fn import_sources(&mut self, folder: bool, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: !folder,
            directories: folder,
            multiple: !folder,
            prompt: Some(
                if folder {
                    "Carpeta de traducciones"
                } else {
                    "JSON, XML Zefania, USFM, SFM o ZIP"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(files))) = picker.await else {
                return;
            };
            if folder
                && let Some(parent) = files.first().and_then(|p| p.parent())
                && parent.join("resources/local-media/479.mkv").is_file()
            {
                let repair = parent.join("resources/local-media/479.mkv");
                let _ = this.update(cx, |d, cx| {
                    if let Some(h) = d.songs.get_mut(478)
                        && h.path.is_none()
                    {
                        h.path = Some(repair.clone());
                        d.prefs.extra_videos.insert(479, repair);
                        d.linked += 1;
                        d.save();
                        cx.notify()
                    }
                });
            }
            let groups = cx
                .background_executor()
                .spawn(async move {
                    let paths = if folder {
                        files
                            .into_iter()
                            .filter_map(|p| std::fs::read_dir(p).ok())
                            .flatten()
                            .flatten()
                            .map(|e| e.path())
                            .filter(|p| p.is_file())
                            .collect()
                    } else {
                        files
                    };
                    lumen_core::formats::batches(paths)
                })
                .await;
            let mut count = 0;
            let mut skipped = 0;
            let mut errors = 0;
            let mut message = String::new();
            for files in groups {
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        let (mut b, p) = lumen_core::formats::prepare(
                            &files,
                            &media_config().with_file_name("biblias"),
                        )?;
                        b.index();
                        Ok::<_, String>((b, p))
                    })
                    .await;
                if this
                    .update(cx, |d, cx| {
                        match result {
                            Ok((b, p)) => {
                                if d.bibles
                                    .iter()
                                    .any(|t| t.abbreviation.eq_ignore_ascii_case(&b.abbreviation))
                                {
                                    skipped += 1
                                } else {
                                    d.bibles.push(b);
                                    d.prefs.imports.push(p);
                                    count += 1;
                                    if d.bibles.len() == 1 {
                                        d.filter()
                                    }
                                }
                            }
                            Err(e) => {
                                errors += 1;
                                message = e
                            }
                        }
                        d.status =
                            format!("Importadas {count} · Repetidas {skipped} · Errores {errors}");
                        cx.notify()
                    })
                    .is_err()
                {
                    return;
                }
            }
            let _ = this.update(cx, |d, cx| {
                d.status = if count + skipped + errors == 0 {
                    "No se encontraron Biblias compatibles".into()
                } else {
                    format!(
                        "Importadas {count} · Repetidas {skipped} · Errores {errors}   {message}"
                    )
                };
                if count > 0 {
                    d.save()
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn attach_video(&mut self, cx: &mut Context<Self>) {
        let i = self.song;
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(format!("Vincular MKV al himno {}", i + 1).into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(files))) = picker.await else {
                return;
            };
            let Some(path) = files.into_iter().next() else {
                return;
            };
            let valid = cx
                .background_executor()
                .spawn(async move {
                    if path
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("mkv"))
                        && backdrop::inspect(&path, true).is_some()
                    {
                        Some(path)
                    } else {
                        None
                    }
                })
                .await;
            let _ = this.update(cx, |d, cx| {
                if let Some(p) = valid
                    && let Some(h) = d.songs.get_mut(i)
                {
                    h.path = Some(p.clone());
                    d.prefs.extra_videos.insert(i + 1, p);
                    d.check_id += 1;
                    d.checking = false;
                    d.checks.clear();
                    d.reviewed = 0;
                    d.track_gap = None;
                    d.checked_video = None;
                    d.linked = d.songs.iter().filter(|h| h.path.is_some()).count();
                    d.status = format!("Video vinculado al himno {}", i + 1);
                    d.save();
                    if d.section == 8 {
                        d.check_songs(cx)
                    }
                } else {
                    d.status = "Elige un archivo MKV con video válido".into()
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn set_songs(&mut self, mut list: Vec<Hymn>) {
        self.check_id += 1;
        self.checking = false;
        self.checks.clear();
        self.reviewed = 0;
        for (i, h) in list.iter_mut().enumerate() {
            if let Some(path) = self
                .prefs
                .extra_videos
                .get(&(i + 1))
                .filter(|p| p.is_file())
            {
                h.path = Some(path.clone())
            }
            if let Some(title) = self.prefs.song_names.get(&(i + 1)) {
                h.title = title.clone();
                h.keys.push_str(&fold(title))
            }
        }
        self.checked_video = None;
        self.linked = list.iter().filter(|h| h.path.is_some()).count();
        self.songs = list;
        if self.music {
            self.filter()
        }
    }
    pub fn check_songs(&mut self, cx: &mut Context<Self>) {
        if self.checking || self.songs.is_empty() {
            return;
        }
        let paths = self
            .songs
            .iter()
            .map(|s| s.path.clone())
            .collect::<Vec<_>>();
        self.checking = true;
        self.reviewed = 0;
        self.checks.clear();
        self.status.clear();
        self.check_id += 1;
        let id = self.check_id;
        cx.spawn(async move |this, cx| {
            let mut it = paths.into_iter().enumerate();
            loop {
                let batch: Vec<_> = it.by_ref().take(12).collect();
                let count = batch.len();
                if count == 0 {
                    break;
                }
                let issues = cx
                    .background_executor()
                    .spawn(async move {
                        batch
                            .into_iter()
                            .filter_map(|(i, p)| match p {
                                Some(p) if p.is_file() => {
                                    lumen_core::short_instrumental(&p).map(|gap| (i, Some(gap)))
                                }
                                _ => Some((i, None)),
                            })
                            .collect::<Vec<_>>()
                    })
                    .await;
                if !this
                    .update(cx, |d, cx| {
                        if id != d.check_id {
                            return false;
                        }
                        d.reviewed += count;
                        d.checks.extend(issues);
                        d.checking = d.reviewed < d.songs.len();
                        if !d.checking {
                            let missing = d.checks.iter().filter(|x| x.1.is_none()).count();
                            d.linked = d.songs.len() - missing;
                            d.durations = missing == 0 && !d.checks.is_empty();
                        }
                        cx.notify();
                        d.checking
                    })
                    .unwrap_or(false)
                {
                    break;
                }
            }
        })
        .detach()
    }
    pub fn choose_image(&mut self, base: bool, cx: &mut Context<Self>) {
        self.choose_media(base, false, cx)
    }
    pub fn choose_media(&mut self, base: bool, video: bool, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(
                if video {
                    "Video local MP4, MKV o WebM"
                } else {
                    "Elige una imagen PNG, JPG o WebP"
                }
                .into(),
            ),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let (path, aspect) = cx
                .background_executor()
                .spawn(async move {
                    let ext = path
                        .extension()
                        .and_then(|x| x.to_str())
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    let allowed = if video {
                        matches!(ext.as_str(), "mp4" | "mkv" | "webm" | "mov")
                    } else {
                        matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp")
                    };
                    let aspect = if allowed {
                        backdrop::inspect(&path, video)
                    } else {
                        None
                    };
                    (path, aspect)
                })
                .await;
            let _ = this.update(cx, |d, cx| {
                if let Some(ar) = aspect {
                    d.status.clear();
                    if base {
                        d.prefs.base = Some(path);
                        d.save()
                    } else if let Some(e) = &mut d.editor {
                        e.look.image = Some(path);
                        e.look.aspect = ar;
                        e.look.video = video;
                        e.look.reset_crop()
                    }
                } else {
                    d.status = "Archivo no compatible o ilegible".into()
                }
                cx.notify()
            });
        })
        .detach()
    }
}
