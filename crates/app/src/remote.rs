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

use remote_api::Request;
struct Call {
    request: Request,
    reply: mpsc::SyncSender<serde_json::Value>,
    sent: Instant,
}

fn pairing_url(address: &str, pin: &str) -> String {
    format!("http://{address}/#pin={pin}")
}

fn pairing_pixels(address: &str, pin: &str) -> image::RgbaImage {
    let code =
        qrcodegen::QrCode::encode_text(&pairing_url(address, pin), qrcodegen::QrCodeEcc::Medium)
            .expect("IPv4 URL fits a QR");
    let size = (code.size() as u32 + 8) * 6;
    image::RgbaImage::from_fn(size, size, |x, y| {
        let c = if code.get_module((x / 6) as i32 - 4, (y / 6) as i32 - 4) {
            0
        } else {
            255
        };
        image::Rgba([c, c, c, 255])
    })
}
fn phone() -> String {
    include_str!("phone.html")
        .replace("/*tokens*/", include_str!("../../../src/tokens.css"))
        .replace("/*remote*/", include_str!("../../../src/remote/remote.css"))
        .replace("/*client*/", include_str!("phone.js"))
}
pub struct Remote {
    pub qr: Arc<RenderImage>,
    pub qr_width: f32,
    pub page_opened: bool,
    page_requested: Arc<AtomicBool>,
    calls: Receiver<Call>,
    last_seen: Option<Instant>,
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
            let json = |cmd: &str| -> Option<serde_json::Value> {
                let raw = request(cmd)?;
                serde_json::from_str(raw.split_once("\r\n\r\n")?.1).ok()
            };
            let passed = (|| -> Option<bool> {
                let before = json(r#"{"action":"snapshot"}"#)?;
                let catalog = json(r#"{"action":"catalog"}"#)?;
                let search = json(r#"{"action":"search","bible":0,"query":"Juan 3:16"}"#)?;
                let preview = json(
                    r#"{"action":"passage","bible":0,"book":43,"chapter":3,"first":16,"last":18,"show":false}"#,
                )?;
                let after = json(r#"{"action":"snapshot"}"#)?;
                let invalid = json(
                    r#"{"action":"passage","bible":0,"book":43,"chapter":3,"first":16,"last":22,"show":true}"#,
                )?;
                let live = json(
                    r#"{"action":"passage","bible":0,"book":43,"chapter":3,"first":16,"last":18,"show":true}"#,
                )?;
                Some(
                    catalog["songs"].as_array()?.len() == 613
                        && catalog["books"].as_array()?.len() == 66
                        && search["results"][0]["title"] == "Juan 3:16"
                        && preview["title"].as_str()?.contains("16–18")
                        && before["title"] == after["title"]
                        && invalid["error"].is_string()
                        && live["title"].as_str()?.contains("16–18"),
                )
            })();
            if passed != Some(true) {
                eprintln!("ENSAYO ERROR mando móvil");
                return;
            }
            eprintln!("ENSAYO OK mando móvil");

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

    pub fn connected(&self) -> bool {
        self.last_seen
            .is_some_and(|t| t.elapsed() < Duration::from_secs(5))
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
        let listener = if ip.is_loopback() {
            TcpListener::bind((ip, 0))?
        } else {
            TcpListener::bind((ip, 8787)).or_else(|_| TcpListener::bind((ip, 0)))?
        };
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?.to_string();
        let pin = rand::random_range(10000000..100000000).to_string();
        let (tx, rx) = mpsc::sync_channel(12);
        let (requests, calls) = mpsc::sync_channel(4);
        let pixels = pairing_pixels(&address, &pin);
        let page_requested = Arc::new(AtomicBool::new(false));
        let remote = Self {
            page_opened: false,
            page_requested: page_requested.clone(),
            qr_width: pixels.width() as f32,
            qr: Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])),
            calls,
            last_seen: None,
            address: address.clone(),
            pin: pin.clone(),
            rx,
            running: Arc::new(AtomicBool::new(true)),
            state: Default::default(),
        };
        let running = remote.running.clone();
        let state = remote.state.clone();
        std::thread::Builder::new().name("lumen-remote".into()).spawn(move||{
 let mut pending=Vec::new();
 let mut attempts=0;let mut since=Instant::now();
 while running.load(Ordering::Acquire){
 let Some((mut stream,request))=next_request(&listener,&mut pending,&running) else{break};
 let _=stream.set_nonblocking(false);
 let _=stream.set_write_timeout(Some(Duration::from_secs(2)));
 if !running.load(Ordering::Acquire){break}
 let mut lines=request.lines();let method=lines.next().unwrap_or("");
 let header=|key:&str|request.lines().skip(1).filter_map(|s|s.split_once(':')).find(|(k,_)|k.eq_ignore_ascii_case(key)).map(|(_,v)|v.trim()).unwrap_or("");
 if since.elapsed()>Duration::from_secs(60){attempts=0;since=Instant::now()}
 let mut body=String::new();
 let (code,mime)=if header("host")!=address{(403,"text/plain")}
 else if matches!(method,"GET / HTTP/1.1"|"GET / HTTP/1.0"|"HEAD / HTTP/1.1"){
   if method.starts_with("GET "){page_requested.store(true,Ordering::Release);body=phone();}
   (200,"text/html")
 }
 else if method!="POST /api HTTP/1.1"{(404,"text/plain")}
 else if attempts>=10{(429,"text/plain")}
 else if header("x-lumen-pin")!=pin{attempts+=1;(403,"text/plain")}
 else{
 let cmd=header("x-lumen-command");
 if cmd=="state"{body=state.lock().unwrap().clone();(200,"text/plain")}
 else if cmd.starts_with('{'){
   if let Ok(request)=serde_json::from_str::<Request>(cmd){
      let (reply,response)=mpsc::sync_channel(1);
      if requests.try_send(Call{request,reply,sent:Instant::now()}).is_ok()
        && let Ok(data)=response.recv_timeout(Duration::from_secs(3)){
          body=data.to_string();(200,"application/json")
      }else{(503,"text/plain")}
   }else{(400,"text/plain")}
 }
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
// Mobile browsers may open speculative connections before sending the real GET.
struct Incoming {
    socket: TcpStream,
    started: Instant,
    bytes: Vec<u8>,
}
fn next_request(
    listener: &TcpListener,
    pending: &mut Vec<Incoming>,
    running: &AtomicBool,
) -> Option<(TcpStream, String)> {
    while running.load(Ordering::Acquire) {
        if pending.len() < 16 {
            match listener.accept() {
                Ok((socket, _)) => {
                    if socket.set_nonblocking(true).is_ok() {
                        pending.push(Incoming {
                            socket,
                            started: Instant::now(),
                            bytes: Vec::with_capacity(1024),
                        });
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => {
                    running.store(false, Ordering::Release);
                    return None;
                }
            }
        }
        let mut i = 0;
        let mut buf = [0; 4096];
        while i < pending.len() {
            let entry = &mut pending[i];
            if entry.started.elapsed() < Duration::from_secs(4) {
                match entry.socket.read(&mut buf) {
                    Ok(n) if n > 0 => {
                        entry.bytes.extend_from_slice(&buf[..n]);
                        if let Some(end) = entry.bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                            let mut done = pending.remove(i);
                            done.bytes.truncate(end);
                            if let Ok(request) = String::from_utf8(done.bytes) {
                                return Some((done.socket, request));
                            }
                            continue;
                        }
                        if entry.bytes.len() < 16384 {
                            i += 1;
                            continue;
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        i += 1;
                        continue;
                    }
                    _ => {}
                }
            }
            pending.remove(i);
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    None
}
impl Desk {
    pub fn remote_tick(&mut self, cx: &mut Context<Self>) {
        let Some(remote) = &mut self.remote else {
            return;
        };
        if !remote.running.load(Ordering::Acquire) {
            self.remote = None;
            self.status = "El mando se detuvo. Actívalo de nuevo.".into();
            cx.notify();
            return;
        }
        if !remote.page_opened && remote.page_requested.load(Ordering::Acquire) {
            remote.page_opened = true;
            cx.notify()
        }
        if let Ok(call) = remote.calls.try_recv() {
            if call.sent.elapsed() < Duration::from_secs(2) {
                let changed = !remote.connected();
                remote.last_seen = Some(Instant::now());
                let result = self.remote_request(call.request, cx);
                let _ = call.reply.send(result);
                if changed {
                    cx.notify()
                }
            }
            return;
        }
        if remote.last_seen.is_some() && !remote.connected() {
            remote.last_seen = None;
            cx.notify()
        }

        let Some(remote) = self.remote.as_ref() else {
            return;
        };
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
    fn qr_includes_session_pin_only_in_fragment() {
        assert_eq!(
            super::pairing_url("192.168.1.9:5000", "12345678"),
            "http://192.168.1.9:5000/#pin=12345678"
        );
    }
    #[test]
    #[ignore = "Requiere Node y jsqr del proyecto"]
    fn decode_pairing_image() {
        use std::process::{Command, Stdio};
        let image = super::pairing_pixels("192.168.100.200:65535", "12345678");
        let mut decoder = Command::new("node")
            .args([
                "-e",
                r#"
          const bytes=require('fs').readFileSync(0);
          const side=Math.sqrt(bytes.length/4);
          const qr=require('jsqr')(new Uint8ClampedArray(bytes),side,side);
          process.stdout.write(qr.data);
        "#,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        decoder
            .stdin
            .take()
            .unwrap()
            .write_all(image.as_raw())
            .unwrap();
        let decoded = decoder.wait_with_output().unwrap();
        assert!(decoded.status.success());
        assert_eq!(
            decoded.stdout,
            b"http://192.168.100.200:65535/#pin=12345678"
        );
    }
    #[test]
    fn mobile_page_while_preconnected() {
        let r = Remote::bind(Ipv4Addr::LOCALHOST).unwrap();
        let _idle = TcpStream::connect(&r.address).unwrap();
        let mut browser = TcpStream::connect(&r.address).unwrap();
        browser
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        write!(
            browser,
            "GET / HTTP/1.1\r\nHost: {}\r\nX-Test: {}\r\n\r\n",
            r.address,
            "a".repeat(5500)
        )
        .unwrap();
        let mut body = String::new();
        browser.read_to_string(&mut body).unwrap();
        assert!(body.starts_with("HTTP/1.1 200") && body.contains("function scan()"));
        assert!(r.page_requested.load(super::Ordering::Acquire));
        assert!(!body.contains(&r.pin));
    }
    #[test]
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
    #[::core::prelude::v1::test]
    fn mobile_contract() {
        let html = super::phone();
        assert!(html.contains("Vincular teléfono") && html.contains("function filterSongs()"));
        assert!(!html.contains("/*client*/") && !html.contains("1962"));
        assert!(
            serde_json::from_str::<super::Request>(
                r#"{"action":"song","number":0,"track":-1,"path":"test"}"#
            )
            .is_err()
        );
        let r = Remote::bind(Ipv4Addr::LOCALHOST).unwrap();
        let mut stream = TcpStream::connect(&r.address).unwrap();
        write!(stream,"POST /api HTTP/1.1\r\nHost: {}\r\nX-Lumen-Pin: {}\r\nX-Lumen-Command: {{\"action\":\"search\",\"bible\":1,\"query\":\"G\\u00e9nesis\"}}\r\n\r\n",r.address,r.pin).unwrap();
        let call = r.calls.recv_timeout(Duration::from_secs(3)).unwrap();
        assert!(matches!(call.request,super::Request::Search{bible:1,query} if query=="Génesis"));
        call.reply.send(serde_json::json!({"results":[]})).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        assert!(response.starts_with("HTTP/1.1 200") && response.ends_with(r#"{"results":[]}"#));
    }
}
