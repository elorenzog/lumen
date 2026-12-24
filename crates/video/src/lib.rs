//! LibVLC 3. The decoder and all its pointers stay on one worker thread.
use libloading::Library;
use std::{
    ffi::{CString, c_char, c_void},
    path::PathBuf,
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    time::{Duration, Instant},
};

pub enum Control {
    Pause(bool),
    Track(i32),
    Volume(i32),
    Seek(i64),
}
#[derive(Debug)]
pub enum Event {
    Playing(i64, i64, i32),
    Ended,
    Error(String),
}
pub struct Player {
    pub commands: Sender<Control>,
    pub events: Receiver<Event>,
    worker: std::thread::JoinHandle<()>,
}
impl Player {
    pub fn shutdown(self) -> std::thread::JoinHandle<()> {
        drop(self.commands);
        self.worker
    }
    pub fn open(hwnd: isize, path: PathBuf, vlc: PathBuf, track: i32, volume: i32) -> Self {
        let (commands, rx) = mpsc::channel();
        let (tx, events) = mpsc::channel();
        let worker = std::thread::spawn(move || {
            if let Err(e) = run(hwnd, path, vlc, track, volume, rx, &tx) {
                let _ = tx.send(Event::Error(e.to_string()));
            }
        });
        Self {
            commands,
            events,
            worker,
        }
    }
}
type Ptr = *mut c_void;
fn run(
    hwnd: isize,
    path: PathBuf,
    vlc: PathBuf,
    mut track: i32,
    volume: i32,
    rx: Receiver<Control>,
    tx: &Sender<Event>,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = CString::new(path.to_str().ok_or("Ruta de video inválida")?)?;
    // SAFETY: Load only the bundled VLC 3 runtime with its adjacent dependencies.
    // All function signatures follow libvlc_media_player.h. Release in reverse order
    // before unloading the library. The HWND is opaque and never dereferenced here.
    unsafe {
        let lib: Library = libloading::os::windows::Library::load_with_flags(
            vlc.to_string_lossy().replace('/', r"\"),
            0x00000100 | 0x00001000,
        )?
        .into();
        macro_rules! api {($($f:ident($($a:ty),*) $(-> $r:ty)?;)+)=>{$(let $f=lib.get::<unsafe extern "C" fn($($a),*) $(->$r)?>(concat!("libvlc_",stringify!($f)).as_bytes())?;)+}}
        api! {
        new(i32,*const *const c_char)->Ptr;
        release(Ptr);
        media_new_path(Ptr,*const c_char)->Ptr;
        media_release(Ptr);
        media_player_new_from_media(Ptr)->Ptr;
        media_player_set_hwnd(Ptr,Ptr);
        media_player_play(Ptr)->i32;
        media_player_set_pause(Ptr,i32);
        media_player_stop(Ptr);
        media_player_release(Ptr);
        media_player_get_time(Ptr)->i64;
        media_player_get_length(Ptr)->i64;
        media_player_set_time(Ptr,i64);
        media_player_get_state(Ptr)->i32;
        media_player_has_vout(Ptr)->u32;
        audio_set_track(Ptr,i32)->i32;
        audio_get_track(Ptr)->i32;
        audio_get_track_count(Ptr)->i32;
        audio_set_volume(Ptr,i32)->i32;
        }
        let args = [c"--no-video-title-show".as_ptr(), c"--no-osd".as_ptr()];
        let instance = new(args.len() as i32, args.as_ptr());
        if instance.is_null() {
            return Err("LibVLC no pudo iniciarse".into());
        }
        let m = media_new_path(instance, file.as_ptr());
        if m.is_null() {
            release(instance);
            return Err("No se pudo abrir el MKV".into());
        }
        let p = media_player_new_from_media(m);
        media_release(m);
        if p.is_null() {
            release(instance);
            return Err("No se pudo crear el reproductor".into());
        }
        media_player_set_hwnd(p, hwnd as Ptr);
        audio_set_volume(p, 0);
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            if media_player_play(p) != 0 {
                return Err("Error al reproducir".into());
            }
            let start = Instant::now();
            let mut ready = false;
            let mut level = volume;
            loop {
                match rx.recv_timeout(Duration::from_millis(100)) {
                    Err(RecvTimeoutError::Disconnected) => break,
                    Err(RecvTimeoutError::Timeout) => {}
                    Ok(Control::Pause(on)) => media_player_set_pause(p, on.into()),
                    Ok(Control::Track(n)) => {
                        track = n;
                        if ready && audio_set_track(p, n) != 0 {
                            return Err("Pista no disponible".into());
                        }
                    }
                    Ok(Control::Volume(v)) => {
                        level = v.clamp(0, 100);
                        if ready {
                            audio_set_volume(p, level);
                        }
                    }
                    Ok(Control::Seek(t)) => media_player_set_time(p, t.max(0)),
                }
                match media_player_get_state(p) {
                    6 => {
                        let _ = tx.send(Event::Ended);
                        break;
                    }
                    7 => return Err("Error de decodificación".into()),
                    _ => {}
                }
                let time = media_player_get_time(p);
                if !ready
                    && time > 0
                    && media_player_has_vout(p) > 0
                    && audio_get_track_count(p) > 1
                {
                    if audio_set_track(p, track) != 0 {
                        return Err("Pista no disponible".into());
                    }
                    audio_set_volume(p, level);
                    ready = true;
                }
                if !ready && start.elapsed().as_secs() > 15 {
                    return Err("No se recibió video y audio".into());
                }
                if ready
                    && tx
                        .send(Event::Playing(
                            time,
                            media_player_get_length(p),
                            audio_get_track(p),
                        ))
                        .is_err()
                {
                    break;
                }
            }
            Ok(())
        })();
        media_player_stop(p);
        media_player_release(p);
        release(instance);
        result
    }
}
