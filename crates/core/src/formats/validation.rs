use super::models::Bible;
use crate::error::{Error, Result};
pub fn bible(b: &Bible) -> Result<()> {
    if !(1..=50000).contains(&b.verses.len())
        || b.abbreviation.trim().is_empty()
        || b.abbreviation.chars().any(char::is_control)
        || b.verses.iter().any(|v| {
            !(1..=66).contains(&v.book)
                || !(1..=65535).contains(&v.chapter)
                || !(1..=65535).contains(&v.verse)
                || v.text.len() > 80000
        })
    {
        return Err(Error::new("format", "Datos de la traducción no válidos"));
    }
    Ok(())
}
