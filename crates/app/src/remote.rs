use super::*;
use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream, UdpSocket},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
pub struct Remote {
    pub address: String,
    pub pin: String,
    rx: Receiver<String>,
    running: Arc<AtomicBool>,
    state: Arc<Mutex<String>>,
}
impl Drop for Remote {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Release)
    }
}
impl Remote {
    pub fn rehearsal() -> io::Result<Self> {
        let remote = Self::bind(Ipv4Addr::LOCALHOST)?;
        let address = remote.address.clone();
        let pin = remote.pin.clone();
        std::thread::spawn(move || {
            let request = |cmd: &str| -> Option<String> {
                let mut s = TcpStream::connect(&address).ok()?;
                s.set_read_timeout(Some(Duration::from_secs(4))).ok()?;
                write!(s,"POST /api HTTP/1.1\r\nHost: {address}\r\nX-Lumen-Pin: {pin}\r\nX-Lumen-Command: {cmd}\r\nContent-Length: 0\r\n\r\n").ok()?;
                let mut r = String::new();
                s.read_to_string(&mut r).ok()?;
                r.starts_with("HTTP/1.1 2").then_some(r)
            };
            std::thread::sleep(Duration::from_secs(4));
            for i in 0..180 {
                let (cmd, expect) = match i % 6 {
                    0 => ("ref=43.3.16", "Juan 3:16"),
                    1 => ("next", "Juan 3:17"),
                    2 => ("prev", "Juan 3:16"),
                    3 => ("black", "Pantalla en negro"),
                    4 => ("base", "Bienvenida"),
                    _ => ("base", "Juan 3:16"),
                };
                if request(cmd).is_none() {
                    eprintln!("ENSAYO ERROR petición {i}");
                    return;
                }
                let mut ok = false;
                for _ in 0..30 {
                    std::thread::sleep(Duration::from_millis(180));
                    if request("state").is_some_and(|r| {
                        r.split_once("\r\n\r\n")
                            .is_some_and(|(_, body)| body.starts_with(expect))
                    }) {
                        ok = true;
                        break;
                    }
                }
                if !ok {
                    eprintln!("ENSAYO ERROR {i} {expect}");
                    return;
                }
                if i % 30 == 29 {
                    eprintln!("ENSAYO OK {}", i + 1)
                }
            }
        });
        Ok(remote)
    }

    pub fn start() -> io::Result<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        socket.connect("192.0.2.1:80")?;
        let std::net::IpAddr::V4(ip) = socket.local_addr()?.ip() else {
            return Err(io::Error::other("Se requiere IPv4"));
        };
        if !ip.is_private() {
            return Err(io::Error::other("Conecta la PC a una red privada"));
        }
        Self::bind(ip)
    }
    fn bind(ip: Ipv4Addr) -> io::Result<Self> {
        let listener = TcpListener::bind((ip, 0))?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?.to_string();
        let pin = rand::random_range(10000000..100000000).to_string();
        let (tx, rx) = mpsc::sync_channel(12);
        let remote = Self {
            address: address.clone(),
            pin: pin.clone(),
            rx,
            running: Arc::new(AtomicBool::new(true)),
            state: Default::default(),
        };
        let running = remote.running.clone();
        let state = remote.state.clone();
        std::thread::Builder::new().name("lumen-remote".into()).spawn(move||{
 let mut attempts=0;let mut since=Instant::now();
 while running.load(Ordering::Acquire){
 let (mut stream,_)=match listener.accept(){Ok(s)=>s,Err(e)if e.kind()==io::ErrorKind::WouldBlock=>{std::thread::sleep(Duration::from_millis(35));continue},Err(_)=>break};
 let _=stream.set_nonblocking(false);
 let _=stream.set_write_timeout(Some(Duration::from_secs(1)));
 let request=read_headers(&mut stream).unwrap_or_default();
 if !running.load(Ordering::Acquire){break}
 let mut lines=request.lines();let method=lines.next().unwrap_or("");
 let header=|key:&str|request.lines().skip(1).filter_map(|s|s.split_once(':')).find(|(k,_)|k.eq_ignore_ascii_case(key)).map(|(_,v)|v.trim()).unwrap_or("");
 if since.elapsed()>Duration::from_secs(60){attempts=0;since=Instant::now()}
 let mut body=String::new();
 let (code,mime)=if header("host")!=address{(403,"text/plain")}
 else if method=="GET / HTTP/1.1"{body=include_str!("phone.html").to_owned();(200,"text/html")}
 else if method!="POST /api HTTP/1.1"{(404,"text/plain")}
 else if attempts>=10{(429,"text/plain")}
 else if header("x-lumen-pin")!=pin{attempts+=1;(403,"text/plain")}
 else{
 let cmd=header("x-lumen-command");
 if cmd=="state"{body=state.lock().unwrap().clone();(200,"text/plain")}
 else if valid(cmd)&&tx.try_send(cmd.into()).is_ok(){(202,"text/plain")}else{(400,"text/plain")}
 };
 let _=write!(stream,"HTTP/1.1 {code} Response\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Frame-Options: DENY\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{body}",body.len());
 }
 })?;
        Ok(remote)
    }
}
fn reference(s: &str) -> Option<(u8, u16, u16)> {
    let mut p = s.split('.');
    let b = p.next()?.parse().ok()?;
    let c = p.next()?.parse().ok()?;
    let v = p.next()?.parse().ok()?;
    ((1..=66).contains(&b) && c > 0 && v > 0 && p.next().is_none()).then_some((b, c, v))
}
fn valid(cmd: &str) -> bool {
    matches!(
        cmd,
        "next"
            | "prev"
            | "project"
            | "pause"
            | "stop"
            | "black"
            | "base"
            | "up"
            | "down"
            | "voice"
            | "music"
            | "forward"
            | "back"
    ) || cmd.split_once('=').is_some_and(|(k, n)| {
        (matches!(k, "song" | "queue") && n.parse::<usize>().is_ok_and(|v| v > 0))
            || (k == "ref" && reference(n).is_some())
    })
}
fn read_headers(stream: &mut TcpStream) -> Option<String> {
    let start = Instant::now();
    let mut buf = [0; 4096];
    let mut size = 0;
    while size < buf.len() {
        let timeout = Duration::from_secs(2).checked_sub(start.elapsed())?;
        stream.set_read_timeout(Some(timeout)).ok()?;
        let n = stream.read(&mut buf[size..]).ok()?;
        if n == 0 {
            return None;
        }
        size += n;
        if let Some(end) = buf[..size].windows(4).position(|x| x == b"\r\n\r\n") {
            return String::from_utf8(buf[..end].to_vec()).ok();
        }
    }
    None
}
impl Desk {
    pub fn remote_tick(&mut self, cx: &mut Context<Self>) {
        let Some(remote) = &self.remote else { return };
        let mut status = match self.cover {
            Some(true) => "Bienvenida".into(),
            Some(false) => "Pantalla en negro".into(),
            None => self
                .output
                .as_ref()
                .map(|s| s.title.clone())
                .unwrap_or("Sin salida".into()),
        };
        if self.player.is_some() {
            status.push_str(if self.paused {
                " · Pausa"
            } else {
                " · Reproduciendo"
            })
        }
        status.push_str(&format!(
            "\nSelección · {}\nPrograma · {} elementos",
            self.slide(self.pick()).title,
            self.queue.len()
        ));
        *remote.state.lock().unwrap() = status;
        let Ok(cmd) = remote.rx.try_recv() else {
            return;
        };
        match cmd.as_str() {
            "next" | "prev" => {
                if let Some(p) = self.live {
                    self.choose(p)
                }
                self.move_by(if cmd == "next" { 1 } else { -1 });
                self.project(cx)
            }
            cmd if cmd.starts_with("ref=") => {
                if let Some((b, c, v)) = reference(&cmd[4..])
                    && let Some(i) = self.bibles.get(self.bible).and_then(|t| t.locate(b, c, v))
                {
                    self.choose(Pick::Text(self.bible, i, 1));
                    self.project(cx)
                } else {
                    self.status = "Referencia del mando no disponible".into()
                }
            }
            "project" => self.project(cx),
            "pause" => self.pause(),
            "stop" => self.stop(cx),
            "black" | "base" => self.curtain(cmd == "base", cx),
            "up" | "down" => self.volume_by(if cmd == "up" { 10 } else { -10 }),
            "voice" | "music" => {
                self.track = if cmd == "voice" { 1 } else { 2 };
                self.send(Control::Track(self.track))
            }
            "forward" | "back" => self.send(Control::Seek(
                (self.time + if cmd == "back" { -10000 } else { 10000 }).max(0),
            )),
            _ => {
                if let Some((key, n)) = cmd.split_once('=')
                    && let Ok(n) = n.parse::<usize>()
                {
                    let p = if key == "song" {
                        self.songs.get(n - 1).map(|_| Pick::Song(n - 1))
                    } else {
                        self.queue.get(n - 1).copied()
                    };
                    if let Some(p) = p {
                        self.choose(p);
                        self.project(cx)
                    }
                }
            }
        }
        cx.notify()
    }
}
#[cfg(test)]
mod tests {
    use super::{Duration, Ipv4Addr, Read, Remote, TcpStream, Write};
    #[::core::prelude::v1::test]
    fn pin_and_commands() {
        assert_eq!(super::reference("43.3.16"), Some((43, 3, 16)));
        assert!(super::reference("67.1.1").is_none());
        assert!(!super::valid("queue=0"));
        let r = Remote::bind(Ipv4Addr::LOCALHOST).unwrap();
        let send = |pin: &str, cmd: &str| {
            let mut s = TcpStream::connect(&r.address).unwrap();
            s.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
            write!(s,"POST /api HTTP/1.1\r\nHost: {}\r\nX-Lumen-Pin: {pin}\r\nX-Lumen-Command: {cmd}\r\nContent-Length: 0\r\n\r\n",r.address).unwrap();
            let mut response = String::new();
            s.read_to_string(&mut response).unwrap();
            response
        };
        assert!(send("wrong", "next").starts_with("HTTP/1.1 403"));
        assert!(send(&r.pin, "invalid").starts_with("HTTP/1.1 400"));
        assert!(r.rx.try_recv().is_err());
        assert!(send(&r.pin, "song=479").starts_with("HTTP/1.1 202"));
        assert_eq!(r.rx.try_recv().unwrap(), "song=479")
    }
}
