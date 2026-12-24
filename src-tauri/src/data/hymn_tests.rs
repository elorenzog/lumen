use super::{hymns, models::Hymn};
use std::{collections::BTreeSet, fs};

fn fixture(number: u32, title: &str) -> Hymn {
    serde_json::from_value(serde_json::json!({"id":format!("h-{number}"),"number":number,"title":title,"path":format!("{number} {title}.mkv"),"duration":60,"tracks":[{"index":1,"label":"Cantado","language":"spa"}],"size":100,"modified":1})).expect("fixture")
}
fn catalog(folder: &std::path::Path) -> hymns::NumberingCatalog {
    let file = folder.join("numbering.json");
    fs::write(
        &file,
        include_bytes!("../../../resources/hymn-numbering.json"),
    )
    .expect("write");
    hymns::read_numbering(&file)
        .expect("catalog")
        .expect("catalog exists")
}
#[test]
fn numbering_attaches_both_editions_when_media_titles_match_public_catalog() {
    // Given all 613 catalog titles with their existing media identities.
    let folder = tempfile::tempdir().expect("directory");
    let catalog = catalog(folder.path());
    let hymns: Vec<_> = catalog
        .entries
        .iter()
        .map(|entry| fixture(entry.number2009, &entry.titles[0]))
        .collect();
    // When annotating the installed media library.
    let annotated = hymns::annotate(&hymns, &catalog);
    // Then the counts and the shared old numbers match the official table.
    assert_eq!(
        annotated
            .iter()
            .filter(|h| h.metadata.number2009.is_some())
            .count(),
        613
    );
    assert_eq!(
        annotated
            .iter()
            .filter(|h| h.metadata.number1962.is_some())
            .count(),
        357
    );
    let shared: Vec<u32> = catalog
        .entries
        .iter()
        .filter(|entry| {
            entry.number1962.is_some_and(|old| {
                catalog
                    .entries
                    .iter()
                    .filter(|other| other.number1962 == Some(old))
                    .count()
                    > 1
            })
        })
        .map(|entry| entry.number2009)
        .collect();
    assert_eq!(
        annotated
            .iter()
            .filter(|h| h.metadata.numbering_conflict)
            .map(|h| h.number)
            .collect::<Vec<_>>(),
        shared
    );
    assert!(
        annotated
            .iter()
            .zip(hymns)
            .all(|(a, b)| (a.id.as_str(), a.number, a.path.as_str())
                == (b.id.as_str(), b.number, b.path.as_str()))
    );
}
#[test]
fn numbering_preserves_manual_values_when_repeated_migration_runs() {
    // Given a media record whose owner manually assigned an old number.
    let folder = tempfile::tempdir().expect("directory");
    let catalog = catalog(folder.path());
    let mut original = fixture(3, "Unidos en espíritu");
    original.metadata.number1962 = Some(99);
    original.metadata.favorite = true;
    original.metadata.lyrics = "Texto personal".into();
    // When rerunning catalog annotation.
    let result = hymns::annotate(&[original.clone()], &catalog);
    // Then no user-assigned metadata is overwritten.
    assert_eq!(result, [original]);
}
#[test]
fn import_merge_keeps_latest_metadata_when_media_probe_finishes_later() {
    // Given a current record edited while an import is running.
    let incoming = fixture(3, "Unidos en espíritu");
    let mut current = incoming.clone();
    current.metadata.favorite = true;
    current.metadata.edition = "1962".into();
    current.metadata.lyrics = "Última edición".into();
    // When the newly probed media is committed.
    let result = hymns::merge_imported_hymns(&[current.clone()], &[incoming], &BTreeSet::new());
    // Then the latest manual metadata survives.
    assert_eq!(result, [current]);
}
#[test]
fn bundled_index_lists_both_editions_before_any_import() {
    // Given the bundled hymnal index and no imported media at all.
    let folder = tempfile::tempdir().expect("directory");
    let file = folder.path().join("index.json");
    fs::write(
        &file,
        include_bytes!("../../../resources/hymn-numbering.json"),
    )
    .expect("write");
    // When loading the index.
    let entries = hymns::read_index(&file).expect("index");
    // Then every title of both editions is browsable, ordered by its new number.
    assert_eq!(entries.len(), 613);
    assert_eq!(entries.first().map(|entry| entry.number2009), Some(1));
    assert_eq!(entries.first().map(|entry| entry.id.as_str()), Some("1"));
    assert!(
        entries
            .windows(2)
            .all(|pair| pair[0].number2009 <= pair[1].number2009)
    );
    assert!(entries.iter().all(|entry| !entry.titles.is_empty()));
    // And the serialized shape the app reads keeps both numbers.
    let value = serde_json::to_value(&entries[0]).expect("JSON");
    assert!(value.get("number2009").is_some());
    assert!(value.get("number1962").is_some());
    // A missing index is not an error: the app simply has none.
    assert!(
        hymns::read_index(&folder.path().join("absent.json"))
            .expect("missing")
            .is_empty()
    );
}

#[test]
fn new_catalog_supplies_equivalence_even_when_titles_differ() {
    // Given the bundled new hymnal catalog and two files with identified
    // editions whose titles are worded differently from the older title list.
    let folder = tempfile::tempdir().expect("directory");
    let catalog = catalog(folder.path());
    let mut modern = fixture(60, "Santo, Santo, Santo");
    modern.metadata.edition = "2009".into();
    let mut old = fixture(3, "Canto distinto");
    old.metadata.edition = "1962".into();
    // When annotating them.
    let result = hymns::annotate(&[modern, old], &catalog);
    // Then the new catalog is authoritative for both numbers.
    assert_eq!(result[0].metadata.number1962, Some(3));
    assert_eq!(result[0].metadata.number2009, Some(60));
    assert_eq!(result[1].metadata.number1962, Some(3));
    assert_eq!(result[1].metadata.number2009, Some(60));
}

#[test]
fn ambiguous_old_number_still_needs_the_title_to_disambiguate() {
    // Given the old number 206, which the official table assigns to two hymns.
    let folder = tempfile::tempdir().expect("directory");
    let catalog = catalog(folder.path());
    let mut ambiguous = fixture(206, "Sin coincidencia");
    ambiguous.metadata.edition = "1962".into();
    let mut resolved = fixture(206, "Dejo el mundo");
    resolved.metadata.edition = "1962".into();
    // When annotating both.
    let result = hymns::annotate(&[ambiguous, resolved], &catalog);
    // Then the ambiguous one is left alone and the titled one resolves.
    assert_eq!(result[0].metadata.number2009, None);
    assert_eq!(result[1].metadata.number2009, Some(252));
}
