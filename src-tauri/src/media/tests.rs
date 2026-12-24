use super::*;
use std::sync::Arc;

pub(super) fn service(name: &str) -> (MediaService, PathBuf) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let directory =
        std::env::temp_dir().join(format!("lumen-rust-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&directory).expect("fixture directory");
    let service = MediaService::new(
        root.join("node_modules/ffmpeg-static/ffmpeg.exe"),
        root.join("node_modules/ffprobe-static/bin/win32/x64/ffprobe.exe"),
        directory.join("cache"),
    )
    .expect("service");
    (service, directory)
}

pub(super) async fn fixture(service: &MediaService, directory: &Path) -> Hymn {
    fixture_with_mp3_rate(service, directory, "44100").await
}

async fn fixture_with_mp3_rate(
    service: &MediaService,
    directory: &Path,
    sample_rate: &str,
) -> Hymn {
    let file = directory.join("001 Fixture dos pistas.mkv");
    let mut arguments: Vec<std::ffi::OsString> = [
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=blue:s=160x90:r=10:d=8",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=440:duration=8",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=880:duration=8",
        "-map",
        "0:v",
        "-map",
        "1:a",
        "-map",
        "2:a",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        "-c:a:0",
        "aac",
        "-c:a:1",
        "libmp3lame",
        "-ar:a:1",
        sample_rate,
        "-shortest",
    ]
    .iter()
    .map(std::ffi::OsString::from)
    .collect();
    arguments.push(file.into_os_string());
    service
        .process
        .run(&service.ffmpeg, &arguments, &CancellationToken::new(), None)
        .await
        .expect("fixture ffmpeg");
    service
        .inspect_hymn(&directory.join("001 Fixture dos pistas.mkv"))
        .await
        .expect("inspect fixture")
}

#[tokio::test]
async fn first_audio_track_plays_the_original_file_without_remuxing() {
    let (service, directory) = service("direct-first-track");
    let _cleanup = scopeguard::guard(directory.clone(), |path| {
        let _ = std::fs::remove_dir_all(path);
    });
    let hymn = fixture(&service, &directory).await;
    let first = hymn.tracks.first().expect("first track").index;
    let target = service
        .prepare_hymn(&hymn, first, CancellationToken::new(), Arc::new(|_| {}))
        .await
        .expect("prepare");
    assert_eq!(
        target,
        PathBuf::from(&hymn.path),
        "The first audio track must be served from the original file"
    );
    assert_eq!(
        std::fs::metadata(&target).expect("metadata").len(),
        std::fs::metadata(&hymn.path).expect("metadata").len(),
        "The original file must not be modified"
    );
    let info = service
        .probe(&target, &CancellationToken::new())
        .await
        .expect("probe");
    assert!(
        info.streams
            .iter()
            .any(|stream| stream.codec_type == "video"
                && stream.codec_name.as_deref() == Some("h264"))
    );
}

#[tokio::test]
async fn a_later_audio_track_still_uses_the_prepared_mp4() {
    let (service, directory) = service("direct-second-track");
    let _cleanup = scopeguard::guard(directory.clone(), |path| {
        let _ = std::fs::remove_dir_all(path);
    });
    let hymn = fixture(&service, &directory).await;
    let second = hymn.tracks.get(1).expect("second track").index;
    let target = service
        .prepare_hymn(&hymn, second, CancellationToken::new(), Arc::new(|_| {}))
        .await
        .expect("prepare");
    assert_ne!(
        target,
        PathBuf::from(&hymn.path),
        "A track other than the first must keep the MP4 remux"
    );
    assert_eq!(
        target.extension().and_then(|extension| extension.to_str()),
        Some("mp4")
    );
    let info = service
        .probe(&target, &CancellationToken::new())
        .await
        .expect("probe");
    assert!(
        info.streams
            .iter()
            .any(|stream| stream.codec_type == "video"
                && stream.codec_name.as_deref() == Some("h264"))
    );
}

#[tokio::test]
async fn selected_tracks_produce_compatible_mp4_and_reuse_only_complete_cache() {
    let (service, directory) = service("tracks");
    let _cleanup = scopeguard::guard(directory.clone(), |path| {
        let _ = std::fs::remove_dir_all(path);
    });
    let hymn = fixture(&service, &directory).await;
    assert_eq!(
        hymn.tracks
            .iter()
            .map(|track| track.index)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
    for track in [1, 2] {
        let target = service
            .prepare_hymn(&hymn, track, CancellationToken::new(), Arc::new(|_| {}))
            .await
            .expect("prepare");
        if track == hymn.tracks[0].index {
            assert_eq!(target, PathBuf::from(&hymn.path));
            continue;
        }
        let info = service
            .probe(&target, &CancellationToken::new())
            .await
            .expect("probe");
        assert_eq!(
            info.streams
                .iter()
                .filter_map(|stream| stream.codec_name.as_deref())
                .collect::<Vec<_>>(),
            vec![
                "h264",
                if cfg!(windows) && track == 2 {
                    "mp3"
                } else {
                    "aac"
                }
            ]
        );
        let before = std::fs::metadata(&target)
            .expect("metadata")
            .modified()
            .expect("mtime");
        let reused = service
            .prepare_hymn(
                &hymn,
                track,
                CancellationToken::new(),
                Arc::new(|_| panic!("cache hit emitted progress")),
            )
            .await
            .expect("reuse");
        assert_eq!(target, reused);
        assert_eq!(
            before,
            std::fs::metadata(&reused)
                .expect("metadata")
                .modified()
                .expect("mtime")
        );
        std::fs::write(&target, b"damaged cache").expect("damage");
        service
            .prepare_hymn(&hymn, track, CancellationToken::new(), Arc::new(|_| {}))
            .await
            .expect("rebuild");
        assert!(
            service
                .probe(&target, &CancellationToken::new())
                .await
                .is_ok()
        );
    }
}

#[tokio::test]
async fn cancellation_of_one_same_track_request_does_not_cancel_another() {
    let (service, directory) = service("independent");
    let _cleanup = scopeguard::guard(directory.clone(), |path| {
        let _ = std::fs::remove_dir_all(path);
    });
    let hymn = fixture(&service, &directory).await;
    let cancelled = CancellationToken::new();
    let cancel_progress = cancelled.clone();
    let first = service.prepare_hymn(
        &hymn,
        2,
        cancelled,
        Arc::new(move |message| {
            if message.ends_with('%') {
                cancel_progress.cancel();
            }
        }),
    );
    let second = service.prepare_hymn(&hymn, 2, CancellationToken::new(), Arc::new(|_| {}));
    let (first, second) = tokio::join!(first, second);
    assert!(first.expect_err("cancelled preparation").is_cancelled());
    assert!(
        service
            .probe(&second.expect("survivor"), &CancellationToken::new())
            .await
            .is_ok()
    );
    let names = std::fs::read_dir(directory.join("cache")).expect("cache");
    assert!(
        names
            .filter_map(std::result::Result::ok)
            .all(|entry| !entry.file_name().to_string_lossy().contains(".tmp"))
    );
}

#[cfg(windows)]
#[tokio::test]
async fn mp3_that_cannot_be_copied_to_mp4_falls_back_to_aac()
-> std::result::Result<(), Box<dyn std::error::Error>> {
    let (service, directory) = service("mp3-fallback");
    let _cleanup = scopeguard::guard(directory.clone(), |path| {
        let _ = std::fs::remove_dir_all(path);
    });
    let hymn = fixture_with_mp3_rate(&service, &directory, "8000").await;
    let token = CancellationToken::new();
    let prepared = service
        .prepare_hymn(&hymn, 2, token.clone(), Arc::new(|_| {}))
        .await?;
    let info = service.probe(&prepared, &token).await?;
    assert_eq!(
        info.streams
            .iter()
            .filter_map(|stream| stream.codec_name.as_deref())
            .collect::<Vec<_>>(),
        vec!["h264", "aac"]
    );
    assert!(cache::cached(&prepared).await?);
    Ok(())
}

#[cfg(windows)]
#[tokio::test]
async fn previous_aac_cache_remains_a_hit() -> std::result::Result<(), Box<dyn std::error::Error>> {
    use sha2::{Digest, Sha256};

    let (service, directory) = service("legacy-aac-cache");
    let _cleanup = scopeguard::guard(directory.clone(), |path| {
        let _ = std::fs::remove_dir_all(path);
    });
    let hymn = fixture(&service, &directory).await;
    // The second track keeps the MP4 remux, so it still exercises the cache.
    let track = hymn.tracks.get(1).expect("second track").index;
    let token = CancellationToken::new();
    let prepared = service
        .prepare_hymn(&hymn, track, token.clone(), Arc::new(|_| {}))
        .await?;
    let metadata = std::fs::metadata(&hymn.path)?;
    let key = format!(
        "{}:{}:{}:{}:v2",
        hymn.id,
        metadata.len(),
        probe::modified_ms(&metadata)?,
        track
    );
    let v2 = directory
        .join("cache")
        .join(format!("{:x}.mp4", Sha256::digest(key)));
    assert_ne!(prepared, v2);
    std::fs::rename(&prepared, &v2)?;
    std::fs::rename(
        cache::suffix(&prepared, ".json"),
        cache::suffix(&v2, ".json"),
    )?;
    let cached = service
        .prepare_hymn(
            &hymn,
            track,
            token,
            Arc::new(|_| panic!("valid v2 cache re-encoded audio")),
        )
        .await?;
    assert_eq!(cached, v2);
    assert!(!prepared.exists());
    Ok(())
}

#[test]
fn codec_policy_copies_video_and_converts_only_incompatible_audio() {
    let video = probe::Stream {
        codec_name: Some("h264".into()),
        pix_fmt: Some("yuv420p".into()),
        ..Default::default()
    };
    let audio = probe::Stream {
        codec_name: Some("mp3".into()),
        ..Default::default()
    };
    assert_eq!(encoding::options(&video, &audio)[..2], ["-c:v", "copy"]);
    assert!(encoding::options(&video, &audio).contains(&"aac"));
}

#[test]
fn direct_playback_needs_the_first_audio_stream_and_decodable_codecs() {
    let video = probe::Stream {
        codec_name: Some("h264".into()),
        pix_fmt: Some("yuv420p".into()),
        ..Default::default()
    };
    let aac = probe::Stream {
        index: 1,
        codec_type: "audio".into(),
        codec_name: Some("aac".into()),
        channels: Some(2),
        ..Default::default()
    };
    let mp3 = probe::Stream {
        index: 2,
        codec_type: "audio".into(),
        codec_name: Some("mp3".into()),
        channels: Some(1),
        ..Default::default()
    };
    // The first audio stream plays directly.
    assert!(encoding::direct_playback(&video, &aac, Some(1)));
    assert!(encoding::direct_playback(&video, &mp3, Some(2)));
    // Any later stream keeps the MP4 remux.
    assert!(!encoding::direct_playback(&video, &mp3, Some(1)));
    assert!(!encoding::direct_playback(&video, &aac, Some(2)));
    // An unknown first stream cannot be trusted.
    assert!(!encoding::direct_playback(&video, &aac, None));
    // Video the WebView2 cannot decode keeps the remux.
    let other_video = probe::Stream {
        codec_name: Some("vp9".into()),
        pix_fmt: Some("yuv420p".into()),
        ..Default::default()
    };
    assert!(!encoding::direct_playback(&other_video, &aac, Some(1)));
    // Audio the WebView2 cannot decode keeps the remux.
    let other_audio = probe::Stream {
        index: 1,
        codec_type: "audio".into(),
        codec_name: Some("opus".into()),
        channels: Some(2),
        ..Default::default()
    };
    assert!(!encoding::direct_playback(&video, &other_audio, Some(1)));
}

#[test]
fn ranges_support_seek_and_reject_invalid_or_unsatisfiable_ranges() {
    assert_eq!(server::byte_range(Some("bytes=3-5"), 10), Some((3, 5)));
    assert_eq!(server::byte_range(Some("bytes=3-"), 10), Some((3, 9)));
    assert_eq!(server::byte_range(Some("bytes=3-99"), 10), Some((3, 9)));
    assert_eq!(server::byte_range(Some("bytes=10-20"), 10), None);
    assert_eq!(server::byte_range(Some("bytes=-5"), 10), None);
    assert_eq!(server::byte_range(Some("bytes=3-5,7-9"), 10), None);
}
