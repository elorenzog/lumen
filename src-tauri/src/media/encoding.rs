use super::probe::Stream;

fn can_copy_video(video: &Stream) -> bool {
    video.codec_name.as_deref() == Some("h264")
        && matches!(video.pix_fmt.as_deref(), Some("yuv420p" | "yuvj420p"))
}

// The WebView2 that LUMEN ships decodes H.264 video with AAC or MP3 audio
// inside Matroska, so a compatible file can be served unchanged instead of
// being remuxed to MP4.
fn can_decode_directly(video: &Stream, audio: &Stream) -> bool {
    can_copy_video(video)
        && matches!(audio.codec_name.as_deref(), Some("aac" | "mp3"))
        && matches!(audio.channels, Some(1 | 2))
}

/// Whether the original file can be played as-is for the selected track.
/// The WebView2 runtime exposes no `audioTracks` selector and always decodes the
/// first audio stream, so the direct route only applies to that stream.
pub(super) fn direct_playback(
    video: &Stream,
    audio: &Stream,
    first_audio_index: Option<u32>,
) -> bool {
    first_audio_index == Some(audio.index) && can_decode_directly(video, audio)
}

pub(super) fn mp3_copy_options(video: &Stream, audio: &Stream) -> Option<[&'static str; 4]> {
    (cfg!(windows)
        && can_copy_video(video)
        && audio.codec_name.as_deref() == Some("mp3")
        && matches!(audio.channels, Some(1 | 2)))
    .then_some(["-c:v", "copy", "-c:a", "copy"])
}

pub(super) fn options(video: &Stream, audio: &Stream) -> Vec<&'static str> {
    let copy_audio = audio.codec_name.as_deref() == Some("aac")
        && audio.channels.unwrap_or(2) <= 2
        && matches!(audio.profile.as_deref(), None | Some("LC"));
    let mut options = if can_copy_video(video) {
        vec!["-c:v", "copy"]
    } else {
        vec![
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "20",
            "-pix_fmt",
            "yuv420p",
            "-vf",
            "scale=trunc(iw/2)*2:trunc(ih/2)*2",
        ]
    };
    options.extend(if copy_audio {
        vec!["-c:a", "copy"]
    } else {
        vec!["-c:a", "aac", "-b:a", "192k", "-ac", "2"]
    });
    options
}
