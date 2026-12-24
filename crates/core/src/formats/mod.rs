//! Local import adapters ported from the original LUMEN data layer.
mod domain;
mod imports;
mod models;
mod usfm;
mod validation;
mod xml;
use super::Bible;
use std::path::{Path, PathBuf};

pub fn batches(files: Vec<PathBuf>) -> Vec<Vec<PathBuf>> {
    let mut books = Vec::new();
    let mut groups = Vec::new();
    for file in files {
        match imports::extension(&file).as_str() {
            "usfm" | "sfm" => books.push(file),
            "json" | "xml" | "zip"
                if !imports::basename(&file).eq_ignore_ascii_case("catalog.json") =>
            {
                groups.push(vec![file])
            }
            _ => {}
        }
    }
    if !books.is_empty() {
        groups.push(books)
    }
    groups
}
pub fn prepare(files: &[PathBuf], dir: &Path) -> Result<(Bible, PathBuf), String> {
    let first = files.first().ok_or("Sin archivos")?;
    if imports::extension(first) == "json"
        && let Ok(b) = Bible::read(first)
    {
        return Ok((b, first.clone()));
    }
    let mut source = imports::import_bible_files(files).map_err(|e| e.to_string())?;
    if matches!(source.abbreviation.as_str(), "JSON" | "USFM" | "XML") {
        let name = source
            .name
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(18)
            .collect::<String>();
        if !name.is_empty() {
            source.abbreviation = name
        }
    }
    let bytes = serde_json::to_vec(&source).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let id = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = dir.join(format!("bible-{id}.json"));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok((Bible::read(&path)?, path))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn usfm_books() {
        let b = usfm::parse_usfm("\\id JHN\n\\c 3\n\\v 16 Texto de prueba.\n\\v 17 Otro texto.")
            .unwrap();
        assert_eq!(
            (b.len(), b[0].book, b[0].chapter, b[0].verse),
            (2, 43, 3, 16)
        );
    }
    #[test]
    fn zipped_books() {
        use std::io::Write;
        let path = std::env::temp_dir().join(format!(
            "lumen-test-{}-{}.zip",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let file = std::fs::File::create_new(&path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        for (n, code) in ["GEN", "JHN"].into_iter().enumerate() {
            zip.start_file(
                format!("{n}.usfm"),
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            writeln!(zip, "\\id {code}\n\\c 1\n\\v 1 Texto de prueba.").unwrap()
        }
        drop(zip.finish().unwrap());
        let result = imports::import_bible_files(std::slice::from_ref(&path));
        std::fs::remove_file(path).unwrap();
        let b = result.unwrap();
        assert_eq!(b.verses.len(), 2);
        assert_eq!(b.verses[1].book, 43);
    }
    #[test]
    fn xml_verse() {
        let b=imports::import_bible(r#"<XMLBIBLE biblename="Prueba"><BIBLEBOOK bnumber="1"><CHAPTER cnumber="1"><VERS vnumber="1">Texto.</VERS></CHAPTER></BIBLEBOOK></XMLBIBLE>"#,"prueba.xml","test").unwrap();
        assert_eq!(b.verses[0].text, "Texto.");
    }
}
