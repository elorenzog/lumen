use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

pub const BOOKS: &str = "Génesis|Éxodo|Levítico|Números|Deuteronomio|Josué|Jueces|Rut|1 Samuel|2 Samuel|1 Reyes|2 Reyes|1 Crónicas|2 Crónicas|Esdras|Nehemías|Ester|Job|Salmos|Proverbios|Eclesiastés|Cantares|Isaías|Jeremías|Lamentaciones|Ezequiel|Daniel|Oseas|Joel|Amós|Abdías|Jonás|Miqueas|Nahúm|Habacuc|Sofonías|Hageo|Zacarías|Malaquías|Mateo|Marcos|Lucas|Juan|Hechos|Romanos|1 Corintios|2 Corintios|Gálatas|Efesios|Filipenses|Colosenses|1 Tesalonicenses|2 Tesalonicenses|1 Timoteo|2 Timoteo|Tito|Filemón|Hebreos|Santiago|1 Pedro|2 Pedro|1 Juan|2 Juan|3 Juan|Judas|Apocalipsis";
pub fn book(n: u8) -> &'static str {
    BOOKS.split('|').nth(n as usize - 1).unwrap_or("?")
}
pub fn fold(s: &str) -> String {
    s.to_lowercase()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .collect()
}
#[derive(Deserialize)]
pub struct Verse {
    pub book: u8,
    pub chapter: u16,
    pub verse: u16,
    pub text: String,
}
impl Verse {
    pub fn reference(&self) -> String {
        format!("{} {}:{}", book(self.book), self.chapter, self.verse)
    }
}
#[derive(Deserialize)]
pub struct Bible {
    #[serde(default)]
    pub name: String,
    pub abbreviation: String,
    pub verses: Vec<Verse>,
    #[serde(skip)]
    pub chapters: BTreeMap<(u8, u16), usize>,
    #[serde(skip)]
    index: Vec<String>,
}
impl Bible {
    pub fn label(&self) -> String {
        let name = self.name.trim();
        if name.is_empty() || name.eq_ignore_ascii_case(&self.abbreviation) {
            self.abbreviation.clone()
        } else {
            format!("{} · {name}", self.abbreviation)
        }
    }
    pub fn valid_span(&self, start: usize, count: usize) -> bool {
        (1..=6).contains(&count)
            && self
                .verses
                .get(start..start.saturating_add(count))
                .is_some_and(|v| {
                    v.iter()
                        .all(|x| (x.book, x.chapter) == (v[0].book, v[0].chapter))
                })
    }
    pub fn read(path: &Path) -> Result<Self, String> {
        if fs::metadata(path).map_err(|e| e.to_string())?.len() > 40_000_000 {
            return Err("La Biblia supera 40 MB".into());
        }
        let data = fs::read(path).map_err(|e| e.to_string())?;
        let mut b: Self =
            serde_json::from_slice(data.strip_prefix(&[239, 187, 191]).unwrap_or(&data))
                .map_err(|e| e.to_string())?;
        if b.abbreviation.trim().is_empty()
            || b.abbreviation.chars().any(char::is_control)
            || b.abbreviation.chars().count() > 40
        {
            return Err("Abreviatura no válida".into());
        }
        b.verses.retain(|v| {
            (1..=66).contains(&v.book) && v.chapter > 0 && v.verse > 0 && !v.text.trim().is_empty()
        });
        if b.verses.is_empty() {
            return Err("Sin versículos".into());
        }
        b.verses.sort_by_key(|v| (v.book, v.chapter, v.verse));
        for (i, v) in b.verses.iter().enumerate() {
            b.chapters.entry((v.book, v.chapter)).or_insert(i);
        }
        Ok(b)
    }
    pub fn locate(&self, b: u8, c: u16, v: u16) -> Option<usize> {
        let i = self
            .verses
            .partition_point(|x| (x.book, x.chapter, x.verse) < (b, c, v));
        self.verses
            .get(i)
            .filter(|x| (x.book, x.chapter, x.verse) == (b, c, v))
            .map(|_| i)
    }
    pub fn index(&mut self) {
        self.index = self.verses.iter().map(|v| fold(&v.text)).collect()
    }
    pub fn search(&self, q: &str) -> Vec<usize> {
        let query = fold(q.trim());
        let normalized = query.replace(':', " ");
        let mut parts = normalized.split_whitespace().collect::<Vec<_>>();
        let mut nums = vec![];
        while parts.len() > 1 && nums.len() < 2 {
            if let Ok(n) = parts.last().unwrap().parse::<u16>() {
                nums.push(n);
                parts.pop();
            } else {
                break;
            }
        }
        let mut name = parts.join(" ");
        if name == "jn" {
            name = "juan".into()
        }
        if !nums.is_empty() {
            if let Some(i) = BOOKS.split('|').position(|b| fold(b).starts_with(&name)) {
                let b = i as u8 + 1;
                return if nums.len() == 2 {
                    self.locate(b, nums[1], nums[0])
                } else {
                    self.chapters.get(&(b, nums[0])).copied()
                }
                .into_iter()
                .collect();
            }
        }
        self.index
            .iter()
            .enumerate()
            .filter_map(|(i, t)| t.contains(&query).then_some(i))
            .take(100)
            .collect()
    }
}
pub struct Hymn {
    pub title: String,
    pub keys: String,
    pub path: Option<PathBuf>,
}

// mkvmerge writes a DURATION tag for each track at the end of these MKVs.
// Only report a warning for the known video / vocal / backing track layout.
pub fn short_instrumental(path: &Path) -> Option<u64> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = fs::File::open(path).ok()?;
    file.seek(SeekFrom::End(-4096)).ok()?;
    let mut buf = [0; 4096];
    file.read_exact(&mut buf).ok()?;
    duration_gap(&buf)
}

fn duration_gap(buf: &[u8]) -> Option<u64> {
    const TAG: &[u8] = b"DURATION\x44\x87\x92";
    let mut times = Vec::new();
    for part in buf.windows(TAG.len() + 18).filter(|p| p.starts_with(TAG)) {
        let time = std::str::from_utf8(&part[TAG.len()..]).ok()?;
        let mut sections = time.split(':');
        let h = sections.next()?.parse::<u32>().ok()?;
        let m = sections.next()?.parse::<u32>().ok()?;
        let s = sections.next()?.parse::<f64>().ok()?;
        if sections.next().is_some() || m >= 60 || !(0.0..60.0).contains(&s) {
            return None;
        }
        times.push(f64::from(h) * 3600.0 + f64::from(m) * 60.0 + s);
    }
    let [video, voice, instrumental] = times.as_slice() else {
        return None;
    };
    let gap = video - instrumental;
    ((video - voice).abs() < 2. && gap > 5.).then(|| gap.round() as u64)
}

// Some copies of the 2009 collection have mislabeled filenames. Only override
// a number when the Matroska SegmentUID identifies a verified recording.
const RECORDINGS: &[(usize, u128, usize)] = &[
    (612, 0xbe201b2437c2b3db035b7aa03e1f3e95, 613),
    (613, 0xd8baf250c4d7cef8bd7fbdd6ce6bced6, 612),
];

fn has_uid(path: &Path, uid: u128) -> bool {
    use std::io::Read;
    let mut header = Vec::new();
    if fs::File::open(path)
        .and_then(|f| f.take(8192).read_to_end(&mut header))
        .is_err()
    {
        return false;
    }
    header
        .windows(19)
        .any(|w| w.starts_with(&[0x73, 0xa4, 0x90]) && w[3..] == uid.to_be_bytes())
}
fn recording_number(number: usize, path: &Path) -> usize {
    for &(file, uid, actual) in RECORDINGS {
        if number == file && has_uid(path, uid) {
            return actual;
        }
    }
    number
}
pub fn hymns(root: &Path, repairs: &Path) -> Vec<Hymn> {
    let mut list = include_str!("../../../resources/adventista-2009.txt")
        .lines()
        .map(|s| Hymn {
            title: s
                .split('|')
                .max_by_key(|title| title.chars().filter(|c| !c.is_ascii()).count())
                .unwrap_or_default()
                .into(),
            keys: fold(s),
            path: None,
        })
        .collect::<Vec<_>>();
    let mut stack = vec![(root.to_owned(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir()
                && depth < 4
                && !fold(&entry.file_name().to_string_lossy()).contains("antigu")
            {
                stack.push((p, depth + 1));
                continue;
            }
            if !kind.is_file() || !p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mkv")) {
                continue;
            }
            let s = entry.file_name().to_string_lossy().into_owned();
            let n = s
                .trim_start_matches(['(', ' '])
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .and_then(|v| v.parse::<usize>().ok());
            if let Some(i) = n.filter(|i| (1..=list.len()).contains(i)) {
                let i = recording_number(i, &p);
                // This particular copy starts with 476 and then goes black.
                if i == 479 && has_uid(&p, 0x340180aa8c5dff421d9006471ee1f165) {
                    let fixed = repairs.join("479.mkv");
                    if fixed.is_file() {
                        list[i - 1].path.get_or_insert(fixed);
                    }
                    continue;
                }
                list[i - 1].path.get_or_insert(p);
            }
        }
    }
    list
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_only_short_backing_tracks() {
        let mut data = vec![];
        for d in [
            "00:04:26.000000000",
            "00:04:25.938000000",
            "00:03:00.144000000",
        ] {
            data.extend_from_slice(b"DURATION\x44\x87\x92");
            data.extend_from_slice(d.as_bytes());
        }
        assert_eq!(duration_gap(&data), Some(86));
        assert_eq!(duration_gap(&data[..60]), None);
        let i = data.len() - 18;
        data[i..].copy_from_slice(b"00:04:25.100000000");
        assert_eq!(duration_gap(&data), None);
    }
    #[test]
    fn scriptures() {
        for (file, count) in [("rv1909", 31084), ("bll", 31095)] {
            let mut b = Bible::read(&PathBuf::from("../../resources").join(format!("{file}.json")))
                .unwrap();
            assert_eq!(b.verses.len(), count);
            assert!(b.valid_span(0, 6));
            assert!(!b.valid_span(0, 7));
            assert!(!b.valid_span(30, 2));
            b.index();
            assert_eq!(b.search("Jn 3:16"), b.search("Juan 3:16"));
            assert_eq!(b.search("Juan 3:16"), [b.locate(43, 3, 16).unwrap()]);
            assert_eq!(b.search("gen 1:1"), [0]);
            assert!(!b.search("jesus").is_empty());
            assert_eq!(b.search("Apocalipsis 22:21"), [count - 1]);
        }
    }
    #[test]
    fn catalog() {
        let h = hymns(Path::new("missing"), Path::new("missing"));
        assert_eq!(h.len(), 613);
        assert_eq!(h[612].title, "Hoy nos toca trabajar");
    }
    #[test]
    fn replacement_is_specific_to_broken_video() {
        let base = std::env::temp_dir().join(format!("lumen-479-{}", std::process::id()));
        let videos = base.join("songs");
        fs::create_dir_all(&videos).unwrap();
        let file = videos.join("479 original.mkv");
        let repair = base.join("479.mkv");
        let mut header = vec![0x73, 0xa4, 0x90];
        header.extend_from_slice(&0x340180aa8c5dff421d9006471ee1f165u128.to_be_bytes());
        fs::write(&file, header).unwrap();
        assert!(hymns(&videos, &base)[478].path.is_none());
        fs::write(&repair, b"replacement").unwrap();
        assert_eq!(hymns(&videos, &base)[478].path.as_ref(), Some(&repair));
        fs::write(&file, b"another recording").unwrap();
        assert_eq!(hymns(&videos, &base)[478].path.as_ref(), Some(&file));
        fs::remove_file(file).unwrap();
        fs::remove_file(repair).unwrap();
        fs::remove_dir(videos).unwrap();
        fs::remove_dir(base).unwrap();
    }
    #[test]
    fn respects_unrelated_and_corrected_files() {
        let dir = std::env::temp_dir().join(format!("lumen-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("clip.mkv");
        for &(number, uid, expected) in RECORDINGS {
            fs::write(&file, [0; 32]).unwrap();
            assert_eq!(recording_number(number, &file), number);
            let mut header = vec![0x73, 0xa4, 0x90];
            header.extend_from_slice(&uid.to_be_bytes());
            fs::write(&file, header).unwrap();
            assert_eq!(recording_number(number, &file), expected);
            assert_eq!(recording_number(expected, &file), expected);
        }
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}

mod error;
pub mod formats;
