use crate::models::{Hymn, Output};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::Command,
    sync::{oneshot, watch},
};
use tokio_util::sync::CancellationToken;

pub(super) const NATIVE_MEDIA_URL: &str = "lumen:libvlc";

/// The helper ships beside the other tools, and a development build may point
/// at it directly.
fn locate_helper(tools: &Path) -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("LUMEN_LIBVLC_HELPER") {
        let path = PathBuf::from(path);
        return path.is_file().then_some(path);
    }
    let helper = tools.join(if cfg!(windows) {
        "lumen-libvlc-helper.exe"
    } else {
        "lumen-libvlc-helper"
    });
    helper.is_file().then_some(helper)
}

/// LibVLC is looked up in the bundled tools first, then in the VLC
/// installation the user may already have. The first existing runtime wins.
fn locate_runtime(tools: &Path) -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("LUMEN_LIBVLC") {
        let path = PathBuf::from(path);
        return path.is_file().then_some(path);
    }
    let bundled = tools.join("vlc").join("libvlc.dll");
    if bundled.is_file() {
        return Some(bundled);
    }
    for base in ["ProgramFiles", "ProgramFiles(x86)"] {
        let Some(base) = std::env::var_os(base) else {
            continue;
        };
        let candidate = PathBuf::from(base)
            .join("VideoLAN")
            .join("VLC")
            .join("libvlc.dll");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq)]
struct State {
    position: f64,
    volume: f64,
    playing: bool,
    blackout: bool,
}

#[derive(Debug, PartialEq)]
pub(super) enum End {
    Finished,
    Failed,
    Replaced,
}

pub(super) struct Session {
    state: watch::Sender<Option<State>>,
    position: tokio::sync::broadcast::Sender<f64>,
}

impl Clone for Session {
    fn clone(&self) -> Self {
        Self {
            state: self.state.clone(),
            position: self.position.clone(),
        }
    }
}

impl Session {
    /// Subscribes to the positions the native playback reports.
    pub(super) fn position(&self) -> tokio::sync::broadcast::Receiver<f64> {
        self.position.subscribe()
    }

    pub(super) fn sync(&self, output: &Output, volume: f64) {
        let next = Some(State {
            position: output.position_at(super::now()).max(0.0),
            volume: volume.clamp(0.0, 1.0),
            playing: output.playing,
            blackout: output.blackout,
        });
        self.state.send_if_modified(|current| {
            if *current == next {
                return false;
            }
            *current = next;
            true
        });
    }
}
// LibVLC counts a disabling slot at -1, so slot N is the Nth audio stream.
// LUMEN numbers the tracks from 1, so the slot is the track order.
fn audio_slot(hymn: &Hymn, track: u32) -> Option<usize> {
    hymn.tracks
        .iter()
        .position(|candidate| candidate.index == track)
        .map(|position| position + 1)
}

pub(super) async fn start(
    owner: usize,
    tools: &Path,
    hymn: &Hymn,
    track: u32,
    cancellation: &CancellationToken,
) -> Option<(Session, oneshot::Receiver<End>)> {
    let helper = locate_helper(tools)?;
    if !helper.is_absolute() {
        eprintln!("lumen.libvlc: the helper path must be absolute");
        return None;
    }
    let Some(runtime) = locate_runtime(tools) else {
        eprintln!("lumen.libvlc: no LibVLC runtime was found");
        return None;
    };
    if !Path::new(&hymn.path)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("mkv"))
    {
        eprintln!("lumen.libvlc: only MKV files use the native route");
        return None;
    }
    let slot = audio_slot(hymn, track)?;
    let mut command = Command::new(helper);
    command
        .arg(owner.to_string())
        .arg(slot.to_string())
        .arg(hymn.tracks.len().to_string())
        .arg(&hymn.path)
        .env("LUMEN_LIBVLC", runtime)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::inherit())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    let mut child = command.spawn().ok()?;
    let mut input = child.stdin.take()?;
    let stdout = child.stdout.take()?;
    // The helper output is read by its own task, so a pending read is never
    // cancelled by a select and no line is lost.
    let (line_sender, mut line_receiver) = tokio::sync::mpsc::unbounded_channel::<String>();
    tauri::async_runtime::spawn(async move {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if line_sender.send(line).is_err() {
                break;
            }
        }
    });
    let ready = tokio::select! {
        () = cancellation.cancelled() => return None,
        line = tokio::time::timeout(Duration::from_secs(20), line_receiver.recv()) => line,
    };
    if !matches!(ready, Ok(Some(ref line)) if line == "READY") {
        eprintln!("lumen.libvlc: the helper did not report READY: {ready:?}");
        return None;
    }

    let (sender, mut changes) = watch::channel::<Option<State>>(None);
    let (finished, ended) = oneshot::channel();
    let (position_sender, _) = tokio::sync::broadcast::channel::<f64>(64);
    let position_reporter = position_sender.clone();
    tauri::async_runtime::spawn(async move {
        let outcome = loop {
            tokio::select! {
                result = changes.changed() => {
                    if result.is_err() { break End::Replaced; }
                    let current = *changes.borrow_and_update();
                    if let Some(state) = current {
                        let line = format!("{} {} {} {}\n",state.position,state.volume,
                            u8::from(state.playing),u8::from(state.blackout));
                        if !matches!(tokio::time::timeout(Duration::from_millis(300),
                            input.write_all(line.as_bytes())).await, Ok(Ok(()))) {
                            break End::Failed;
                        }
                    }
                }
                line = line_receiver.recv() => {
                    match line {
                        Some(ref line) if line == "ENDED" => break End::Finished,
                        Some(ref line) if line.starts_with("POSITION ") => {
                            // The native playback reports its real position, so
                            // the operator clock follows it instead of driving it.
                            if let Ok(milliseconds) = line[9..].trim().parse::<f64>() {
                                let _ = position_reporter.send(milliseconds / 1000.0);
                            }
                            continue;
                        }
                        _ => break End::Failed,
                    }
                }
            }
        };
        drop(input);
        // The child is reaped in the background: waiting here would block on
        // the output pipe, which the reader task still holds.
        tauri::async_runtime::spawn(async move {
            let _ = tokio::time::timeout(Duration::from_secs(2), child.wait()).await;
        });
        let _ = finished.send(outcome);
    });
    Some((
        Session {
            state: sender,
            position: position_sender,
        },
        ended,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::models::Track;

    #[test]
    fn only_audio_streams_are_counted_for_native_selection() -> Result<(), serde_json::Error> {
        let mut hymn: Hymn = serde_json::from_value(serde_json::json!({
            "id":"sample","number":1,"title":"Test","path":"test.mkv","duration":5,
            "tracks":[],"size":5,"modified":0
        }))?;
        hymn.tracks = [1, 4]
            .into_iter()
            .map(|index| Track {
                index,
                label: String::new(),
                language: String::new(),
            })
            .collect();
        // The LibVLC slot is one-based, because slot zero is the first stream.
        assert_eq!(audio_slot(&hymn, 1), Some(1));
        assert_eq!(audio_slot(&hymn, 4), Some(2));
        assert_eq!(audio_slot(&hymn, 2), None);
        Ok(())
    }
}
