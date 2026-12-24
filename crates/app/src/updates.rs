use super::*;
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read},
    os::windows::process::CommandExt,
    path::Path,
    process::Command,
    time::Instant,
};

const API: &str = "https://api.github.com/repos/elorenzog/lumen/releases/latest";
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const MAX: u64 = 512 * 1024 * 1024;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
    state: String,
}
struct Package {
    version: Version,
    name: String,
    url: String,
    size: u64,
    hash: String,
}

fn package(data: &[u8], current: &str) -> Result<Option<Package>, String> {
    let r: Release = serde_json::from_slice(data).map_err(|_| "Respuesta de GitHub no válida.")?;
    if r.draft || r.prerelease {
        return Ok(None);
    }
    let Some(tag) = r.tag_name.strip_prefix("gpui-v") else {
        return Ok(None);
    };
    let version = Version::parse(tag).map_err(|_| "Versión no válida.")?;
    if !version.pre.is_empty()
        || !version.build.is_empty()
        || version <= Version::parse(current).unwrap()
    {
        return Ok(None);
    }
    let name = format!("LUMEN-{version}-x64.msi");
    let a = r
        .assets
        .into_iter()
        .find(|a| a.name == name && a.state == "uploaded" && (1..=MAX).contains(&a.size))
        .ok_or("La publicación no incluye el MSI x64.")?;
    let hash = a
        .digest
        .as_deref()
        .and_then(|s| s.strip_prefix("sha256:"))
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("Falta el SHA-256 del instalador.")?
        .to_ascii_lowercase();
    let url =
        format!("https://github.com/elorenzog/lumen/releases/download/gpui-v{version}/{name}");
    Ok(Some(Package {
        version,
        name,
        url,
        size: a.size,
        hash,
    }))
}

fn fetch(url: &str, limit: u64, file: Option<&Path>) -> Result<Vec<u8>, String> {
    let system = std::env::var_os("SystemRoot").ok_or("No se encontró Windows.")?;
    let mut cmd = Command::new(PathBuf::from(system).join("System32/curl.exe"));
    cmd.creation_flags(0x08000000).args([
        "-q",
        "--silent",
        "--fail",
        "--location",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--max-redirs",
        "5",
        "--connect-timeout",
        "12",
        "--max-time",
        if file.is_some() { "900" } else { "25" },
        "--max-filesize",
        &limit.to_string(),
        "--user-agent",
        concat!("LUMEN/", env!("CARGO_PKG_VERSION")),
    ]);
    if let Some(path) = file {
        cmd.arg("--output").arg(path);
    }
    let out = cmd
        .arg(url)
        .output()
        .map_err(|_| "No se pudo iniciar curl de Windows.")?;
    if !out.status.success() {
        return Err("No se pudo descargar desde GitHub. Comprueba la conexión y reintenta.".into());
    }
    Ok(out.stdout)
}
fn verified(path: &Path, p: &Package) -> io::Result<bool> {
    let mut file = fs::File::open(path)?;
    if file.metadata()?.len() != p.size {
        return Ok(false);
    }
    let mut hash = Sha256::new();
    let mut buffer = [0; 65536];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n])
    }
    Ok(hash
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
        == p.hash)
}
fn download(p: &Package, dir: &Path) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|_| "No se pudo crear la carpeta de actualizaciones.")?;
    let dest = dir.join(&p.name);
    if verified(&dest, p).unwrap_or(false) {
        return Ok(dest);
    }
    let temp = dest.with_extension(format!("{}.part", std::process::id()));
    let result = (|| {
        fetch(&p.url, p.size, Some(&temp))?;
        if !verified(&temp, p).unwrap_or(false) {
            return Err("El instalador no pasó la comprobación SHA-256.".into());
        }
        fs::rename(&temp, &dest).map_err(|_| "No se pudo guardar el instalador.")?;
        Ok(dest)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

pub struct Updates {
    pub message: String,
    pub ready: Option<PathBuf>,
    pub busy: bool,
    next: Instant,
}
impl Default for Updates {
    fn default() -> Self {
        Self {
            message: String::new(),
            ready: None,
            busy: false,
            next: Instant::now() + Duration::from_secs(8),
        }
    }
}
impl Desk {
    pub fn update_tick(&mut self, cx: &mut Context<Self>) {
        if !self.prefs.manual_updates
            && !self.smoke
            && !*SIMULATION
            && !self.updates.busy
            && Instant::now() >= self.updates.next
        {
            self.check_updates(cx)
        }
    }
    pub fn check_updates(&mut self, cx: &mut Context<Self>) {
        if self.updates.busy {
            return;
        }
        self.updates.busy = true;
        self.updates.message = "Consultando GitHub…".into();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async { package(&fetch(API, 2 * 1024 * 1024, None)?, CURRENT) })
                .await;
            let result = match result {
                Ok(Some(p)) => {
                    if this
                        .update(cx, |d, cx| {
                            d.updates.message =
                                format!("Descargando LUMEN {} en segundo plano…", p.version);
                            cx.notify()
                        })
                        .is_err()
                    {
                        return;
                    }
                    cx.background_executor()
                        .spawn(async move {
                            download(&p, &media_config().with_file_name("Actualizaciones"))
                                .map(Some)
                        })
                        .await
                }
                Ok(None) => Ok(None),
                Err(e) => Err(e),
            };
            let _ = this.update(cx, |d, cx| {
                let u = &mut d.updates;
                u.busy = false;
                u.next = Instant::now()
                    + Duration::from_secs(if result.is_err() { 3600 } else { 21600 });
                match result {
                    Ok(Some(path)) => {
                        u.message = format!(
                            "{} descargado y verificado. Cierra LUMEN antes de instalar.",
                            path.file_name().unwrap().to_string_lossy()
                        );
                        u.ready = Some(path)
                    }
                    Ok(None) => {
                        u.ready = None;
                        u.message = "No hay una versión estable más reciente.".into()
                    }
                    Err(e) => u.message = e,
                }
                cx.notify()
            });
        })
        .detach()
    }
}

#[cfg(test)]
mod tests {
    use super::{package, verified};
    use serde_json::json;
    #[test]
    #[ignore = "Descarga la última publicación estable de GitHub"]
    fn published_msi() {
        let data = super::fetch(super::API, 2 * 1024 * 1024, None).unwrap();
        let p = package(&data, "0.0.0").unwrap().unwrap();
        let dir = std::env::temp_dir().join(format!("lumen-release-{}", std::process::id()));
        let file = super::download(&p, &dir).unwrap();
        assert!(verified(&file, &p).unwrap());
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn stable_msi_only() {
        let mut r = json!({"tag_name":"gpui-v1.10.0","draft":false,"prerelease":false,"assets":[{"state":"uploaded","size":3,"name":"LUMEN-1.10.0-x64.msi","digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}]});
        let parse = |r: &serde_json::Value, v| package(r.to_string().as_bytes(), v);
        let p = parse(&r, "1.9.0").unwrap().unwrap();
        let path = std::env::temp_dir().join(format!("lumen-hash-{}", std::process::id()));
        std::fs::write(&path, b"abc").unwrap();
        assert!(verified(&path, &p).unwrap());
        std::fs::write(&path, b"abd").unwrap();
        assert!(!verified(&path, &p).unwrap());
        std::fs::remove_file(path).unwrap();
        assert!(parse(&r, "1.10.0").unwrap().is_none());
        assert!(parse(&r, "2.0.0").unwrap().is_none());
        r["prerelease"] = json!(true);
        assert!(parse(&r, "1.0.0").unwrap().is_none());
        r["prerelease"] = json!(false);
        r["assets"][0]["digest"] = json!(null);
        assert!(parse(&r, "1.0.0").is_err());
        r["tag_name"] = json!("v9.9.9");
        assert!(parse(&r, "1.0.0").unwrap().is_none());
    }
}
