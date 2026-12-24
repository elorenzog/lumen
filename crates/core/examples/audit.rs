//! Read each local MKV from start to finish, decoding both audio streams and video keyframes.
use std::{
    io::Write,
    os::windows::process::CommandExt,
    path::Path,
    process::Command,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};
fn main() {
    let root = std::env::args()
        .nth(1)
        .unwrap_or_else(|| r"D:\Himnario".into());
    let list = lumen_core::hymns(Path::new(&root), Path::new("resources/local-media"));
    let log = Mutex::new(std::fs::File::create("target/audit.csv").unwrap());
    writeln!(
        log.lock().unwrap(),
        "himno;estado;segundos_faltantes_instrumental;detalle"
    )
    .unwrap();
    let failed = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for first in (0..list.len()).step_by(154) {
            let end = (first + 154).min(list.len());
            let list = &list;
            let log = &log;
            let failed = &failed;
            scope.spawn(move || {
                for i in first..end {
                    let mut gap = 0;
                    let result = if let Some(p) = &list[i].path {
                        gap = lumen_core::short_instrumental(p).unwrap_or_default();
                        let out = Command::new("src-tauri/tools/ffmpeg.exe")
                            .creation_flags(0x08000000)
                            .args([
                                "-nostdin",
                                "-v",
                                "error",
                                "-threads",
                                "1",
                                "-skip_frame",
                                "nokey",
                                "-i",
                            ])
                            .arg(p)
                            .args([
                                "-map", "0:v:0", "-map", "0:a:0", "-map", "0:a:1", "-threads", "1",
                                "-f", "null", "-",
                            ])
                            .output()
                            .unwrap();
                        if out.status.success() && out.stderr.is_empty() {
                            String::new()
                        } else {
                            format!(
                                "{} {}",
                                out.status,
                                String::from_utf8_lossy(&out.stderr)
                                    .lines()
                                    .next()
                                    .unwrap_or_default()
                            )
                        }
                    } else {
                        "Sin archivo".into()
                    };
                    let state = if !result.is_empty() {
                        failed.fetch_add(1, Ordering::Relaxed);
                        "ERROR"
                    } else if gap > 0 {
                        "CORTA"
                    } else {
                        "OK"
                    };
                    writeln!(
                        log.lock().unwrap(),
                        "{};{};{};{}",
                        i + 1,
                        state,
                        gap,
                        result
                    )
                    .unwrap()
                }
            });
        }
    });
    println!(
        "{} títulos, {} errores",
        list.len(),
        failed.load(Ordering::Relaxed)
    );
}
