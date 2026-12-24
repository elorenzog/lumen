use super::*;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub enum Request {
    Snapshot,
    Catalog,
    Search {
        bible: usize,
        query: String,
    },
    Passage {
        bible: usize,
        book: u8,
        chapter: u16,
        first: u16,
        last: u16,
        show: bool,
    },
    Song {
        number: usize,
        track: i32,
    },
    Item {
        index: usize,
        title: String,
    },
    Volume {
        value: i32,
    },
    Seek {
        generation: u64,
        track: i32,
        position: i64,
    },
    Open {
        display: usize,
    },
}

fn span(b: &Bible, book: u8, chapter: u16, first: u16, last: u16) -> Option<(usize, usize)> {
    let i = b.locate(book, chapter, first)?;
    let n = usize::from(last.checked_sub(first)?) + 1;
    (b.valid_span(i, n) && b.verses[i + n - 1].verse == last).then_some((i, n))
}
fn problem(message: &str) -> Value {
    json!({"error":message})
}

impl Desk {
    fn program_title(&self, p: Pick) -> String {
        match p {
            Pick::Song(i) => format!("{:03} · {}", i + 1, self.songs[i].title),
            Pick::Text(b, i, n) => {
                let bible = &self.bibles[b];
                let mut title = bible.verses[i].reference();
                if n > 1 {
                    title.push_str(&format!("–{}", bible.verses[i + n - 1].verse))
                }
                format!("{title} · {}", bible.abbreviation)
            }
        }
    }
    fn snapshot(&self, cx: &Context<Self>) -> Value {
        let displays = cx
            .displays()
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let size = d.bounds().size;
                format!(
                    "Pantalla {} · {} × {}",
                    i + 1,
                    f32::from(size.width),
                    f32::from(size.height)
                )
            })
            .collect::<Vec<_>>();
        let program = self
            .queue
            .iter()
            .map(|&p| self.program_title(p))
            .collect::<Vec<_>>();
        let bibles = self
            .bibles
            .iter()
            .map(|b| &b.abbreviation)
            .collect::<Vec<_>>();
        let title = match self.cover {
            Some(true) => "Bienvenida",
            Some(false) => "Pantalla negra",
            None => self
                .output
                .as_ref()
                .map_or("Sin contenido", |s| s.title.as_str()),
        };
        json!({"title":title,"body":self.output.as_ref().filter(|_|self.cover.is_none()).map(|s|&s.body),
            "open":self.screen.is_some(),"cover":self.cover,"video":self.player.is_some(),
            "paused":self.paused,"time":self.time,"length":self.length,"track":self.actual,
            "volume":self.volume,"generation":self.generation,"displays":displays,"display":self.display,
            "bibles":bibles,"bible":self.bible,"program":program})
    }
    pub(super) fn remote_request(&mut self, request: Request, cx: &mut Context<Self>) -> Value {
        use Request::*;
        match request {
            Snapshot => return self.snapshot(cx),
            Catalog => {
                return json!({"books":lumen_core::BOOKS.split('|').collect::<Vec<_>>(),
                "songs":self.songs.iter().map(|h|json!([h.title,h.path.is_some()])).collect::<Vec<_>>() });
            }
            Search { bible, query } => {
                let Some(b) = self.bibles.get(bible) else {
                    return problem("Actualiza la biblioteca.");
                };
                if query.trim().is_empty() || query.len() > 480 {
                    return problem("Revisa la búsqueda.");
                }
                return json!({"results":b.search(&query).iter().take(60).map(|&i|{
                    let v=&b.verses[i];
                    json!({"title":v.reference(),"text":v.text,"book":v.book,"chapter":v.chapter,"first":v.verse,"last":v.verse})
                }).collect::<Vec<_>>()});
            }
            Passage {
                bible,
                book,
                chapter,
                first,
                last,
                show,
            } => {
                let Some((i, n)) = self
                    .bibles
                    .get(bible)
                    .and_then(|b| span(b, book, chapter, first, last))
                else {
                    return problem(
                        "Elige de uno a seis versículos consecutivos del mismo capítulo.",
                    );
                };
                let p = Pick::Text(bible, i, n);
                if !show {
                    return json!({"title":self.program_title(p),"text":self.bibles[bible].verses[i..i+n].iter().map(|v|v.text.as_str()).collect::<Vec<_>>().join(" ")});
                }
                self.choose(p);
                self.project(cx)
            }
            Song { number, track } => {
                if number == 0
                    || !matches!(track, 1 | 2)
                    || !self
                        .songs
                        .get(number - 1)
                        .and_then(|h| h.path.as_ref())
                        .is_some_and(|p| p.is_file())
                {
                    return problem("Video o pista no disponible. Actualiza el catálogo.");
                }
                self.track = track;
                self.choose(Pick::Song(number - 1));
                self.project(cx)
            }
            Item { index, title } => {
                let Some(&p) = self
                    .queue
                    .get(index)
                    .filter(|&&p| self.program_title(p) == title)
                else {
                    return problem("El programa cambió. Vuelve a seleccionar el elemento.");
                };
                if let Pick::Song(i) = p
                    && !self.songs[i].path.as_ref().is_some_and(|p| p.is_file())
                {
                    return problem("Video no disponible.");
                }
                self.choose(p);
                self.project(cx)
            }
            Volume { value } if (0..=100).contains(&value) => self.volume_by(value - self.volume),
            Seek {
                generation,
                track,
                position,
            } => {
                if self.player.is_none()
                    || generation != self.generation
                    || track != self.actual
                    || !(0..=self.length).contains(&position)
                {
                    return problem("Cambió la reproducción. Elige otra vez la posición.");
                }
                self.send(Control::Seek(position))
            }
            Open { display } if display < cx.displays().len() => {
                if display != self.display {
                    self.stop(cx);
                    self.display = display;
                }
                if self.screen.is_none() {
                    self.curtain(true, cx)
                }
            }
            _ => return problem("Valor fuera de rango."),
        }
        cx.notify();
        self.snapshot(cx)
    }
}
