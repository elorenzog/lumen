use super::*;
use base64::prelude::*;
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    os::windows::process::CommandExt,
    path::Path,
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    time::Instant,
};

const API: &str = "https://api.github.com/repos/elorenzog/lumen/releases/latest";
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const MAX: u64 = 512 * 1024 * 1024;

#[derive(Deserialize)]
struct Release {
    body: Option<String>,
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
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Package {
    pub version: Version,
    pub notes: String,
    pub signed: bool,
    name: String,
    url: String,
    size: u64,
    hash: String,
}

fn package(r: Release, current: &str) -> Result<Option<Package>, String> {
    if r.draft || r.prerelease {
        return Ok(None);
    }
    let Some(tag) = r.tag_name.strip_prefix("gpui-v") else {
        return Err("La última publicación de GitHub pertenece a otra edición de Lumen.".into());
    };
    let version = Version::parse(tag).map_err(|_| "Versión no válida.")?;
    if !version.pre.is_empty()
        || !version.build.is_empty()
        || version <= Version::parse(current).unwrap()
    {
        return Ok(None);
    }
    let name = format!("LUMEN-{version}-x64.msi");
    let signed = r.assets.iter().any(|a| {
        a.name == format!("{name}.sig") && a.state == "uploaded" && (1..=16384).contains(&a.size)
    });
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
        notes: r
            .body
            .unwrap_or_default()
            .trim()
            .chars()
            .take(12000)
            .collect(),
        signed,
        version,
        name,
        url,
        size: a.size,
        hash,
    }))
}

fn fetch_failure(code: Option<i32>, checking: bool) -> String {
    let action = if checking {
        "buscar actualizaciones"
    } else {
        "descargar el archivo"
    };
    let reason = match code {
        Some(5 | 6) => {
            "Windows no pudo resolver la dirección de GitHub o del proxy. Revisa la conexión de red."
        }
        Some(7 | 28) => "GitHub no respondió. Comprueba la conexión y vuelve a intentarlo.",
        Some(22) => {
            "GitHub rechazó la solicitud o la publicación no está disponible. Inténtalo más tarde."
        }
        Some(23) => "Revisa el espacio disponible y los permisos de la carpeta de descargas.",
        Some(35 | 60) => "No se pudo verificar la conexión segura con GitHub.",
        Some(63) => "La respuesta superó el tamaño permitido.",
        _ => "Vuelve a intentarlo o consulta el registro de diagnóstico.",
    };
    format!("No se pudo {action}. {reason}")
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
        log_event(&format!(
            "Solicitud a GitHub fallida (curl {:?})",
            out.status.code()
        ));
        return Err(fetch_failure(out.status.code(), url == API));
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
fn download(p: &Package, dir: &Path, progress: &AtomicU8) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|_| "No se pudo crear la carpeta de actualizaciones.")?;
    let dest = dir.join(&p.name);
    if verified(&dest, p).unwrap_or(false) {
        return Ok(dest);
    }
    let temp = dest.with_extension(format!("{}.part", std::process::id()));
    let result = (|| {
        fetch(&p.url, p.size, Some(&temp))?;
        progress.store(100, Ordering::Relaxed);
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

fn latest() -> Result<Option<Package>, String> {
    let data = fetch(API, 2 * 1024 * 1024, None)?;
    let release: Release =
        serde_json::from_slice(&data).map_err(|_| "Respuesta de GitHub no válida.")?;
    if let Some(tag) = release.tag_name.strip_prefix("gpui-v")
        && let Ok(version) = Version::parse(tag)
    {
        log_event(&format!("GitHub respondió. Versión publicada {version}"));
    }
    package(release, CURRENT)
}
fn log_path() -> PathBuf {
    media_config().with_file_name("Lumen.log")
}
pub(super) fn log_event(event: &str) {
    let path = log_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if fs::metadata(&path).is_ok_and(|m| m.len() > 1024 * 1024) {
        let _ = fs::rename(&path, path.with_extension("old.log"));
    }
    if let Ok(mut out) = fs::OpenOptions::new().append(true).create(true).open(path) {
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let _ = writeln!(out, "{time} | Lumen {CURRENT} | {event}");
    }
}

fn decode(data: &[u8]) -> Result<String, String> {
    let encoded = std::str::from_utf8(data).map_err(|_| "Formato de firma incorrecto.")?;
    String::from_utf8(
        BASE64_STANDARD
            .decode(encoded.trim())
            .map_err(|_| "Firma no válida.")?,
    )
    .map_err(|_| "Firma dañada.".into())
}
fn check_signature(mut file: &fs::File, p: &Package, key: &str, sig: &str) -> Result<(), String> {
    let key = PublicKey::decode(key).map_err(|_| "Clave pública incorrecta.")?;
    let sig = Signature::decode(sig).map_err(|_| "Firma no reconocida.")?;
    for field in [format!("version:{}", p.version), format!("file:{}", p.name)] {
        if !sig.trusted_comment().split('\t').any(|v| v == field) {
            return Err("La firma no corresponde a esta versión de Lumen.".into());
        }
    }
    let mut stream = key
        .verify_stream(&sig)
        .map_err(|_| "Firma incompatible con Lumen.")?;
    let mut buffer = [0; 65536];
    loop {
        let n = file
            .read(&mut buffer)
            .map_err(|_| "No se pudo leer el instalador.")?;
        if n == 0 {
            break;
        }
        stream.update(&buffer[..n]);
    }
    stream
        .finalize()
        .map_err(|_| "La firma del instalador no es válida.".into())
}

fn prepare(p: &Package, progress: &AtomicU8) -> Result<PathBuf, String> {
    let fresh = latest()?.ok_or("Esta versión ya no está disponible.")?;
    if fresh != *p {
        return Err("La publicación cambió. Pulsa Buscar ahora.".into());
    }
    let path = download(
        p,
        &media_config().with_file_name("Actualizaciones"),
        progress,
    )?;
    if p.signed {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../../../src-tauri/tauri.conf.json"))
                .map_err(|_| "Configuración de firma incorrecta.")?;
        let key = decode(
            config["plugins"]["updater"]["pubkey"]
                .as_str()
                .ok_or("Falta la clave de Lumen.")?
                .as_bytes(),
        )?;
        let sig = decode(&fetch(&format!("{}.sig", p.url), 16384, None)?)?;
        let file = fs::File::open(&path).map_err(|_| "No se pudo abrir el MSI.")?;
        check_signature(&file, p, &key, &sig)?;
    }
    Ok(path)
}

fn launch_installer(path: &Path, p: &Package) -> Result<(), String> {
    let windows = std::env::var_os("SystemRoot").ok_or("No se encontró Windows.")?;
    let exe = std::env::current_exe().map_err(|_| "No se encontró Lumen.")?;
    Command::new(PathBuf::from(windows).join("System32/WindowsPowerShell/v1.0/powershell.exe"))
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("install-update.ps1"),
        ])
        .env("LUMEN_PARENT", std::process::id().to_string())
        .env("LUMEN_MSI", path)
        .env("LUMEN_HASH", &p.hash)
        .env("LUMEN_PREVIOUS", exe)
        .current_dir(path.parent().unwrap())
        .creation_flags(0x08000000)
        .spawn()
        .map_err(|_| "No se pudo abrir el instalador de Windows.")?;
    Ok(())
}
pub struct Updates {
    pub message: String,
    pub available: Option<Package>,
    pub manual_file: Option<PathBuf>,
    pub checking: bool,
    pub installing: bool,
    pub progress: u8,
    pub error: bool,
    complete: Arc<AtomicU8>,
    startup: Option<Instant>,
}
impl Default for Updates {
    fn default() -> Self {
        log_event("Inicio de la aplicación");
        let failed = std::env::args().any(|a| a == "--update-failed");
        Self {
            message: if failed {
                "Windows no completó la instalación. Revisa el registro e inténtalo de nuevo."
                    .into()
            } else {
                String::new()
            },
            available: None,
            manual_file: None,
            checking: false,
            installing: false,
            progress: 0,
            error: failed,
            complete: Default::default(),
            startup: (!failed).then(|| Instant::now() + Duration::from_secs(5)),
        }
    }
}
impl Desk {
    pub fn show_log(&mut self, cx: &mut Context<Self>) {
        log_event("Consulta del registro");
        let path = log_path();
        if path.exists() {
            cx.reveal_path(&path)
        } else {
            self.updates.message = "No se pudo abrir el registro.".into();
            self.updates.error = true
        }
    }
    pub fn update_tick(&mut self, cx: &mut Context<Self>) {
        if self.updates.startup.is_some_and(|t| Instant::now() >= t) {
            self.updates.startup = None;
            if !self.prefs.manual_updates && !self.smoke && !*SIMULATION {
                self.find_updates(false, cx)
            }
        }
        let u = &mut self.updates;
        if u.installing
            && let Some(p) = &u.available
        {
            let temp = media_config()
                .with_file_name("Actualizaciones")
                .join(&p.name)
                .with_extension(format!("{}.part", std::process::id()));
            let pct = if u.complete.load(Ordering::Relaxed) == 100 {
                100
            } else {
                fs::metadata(temp)
                    .map(|m| (m.len().min(p.size) * 100 / p.size) as u8)
                    .unwrap_or(0)
            };
            if u.progress < pct {
                u.progress = pct;
                cx.notify()
            }
        }
    }
    pub fn check_updates(&mut self, cx: &mut Context<Self>) {
        self.find_updates(true, cx)
    }
    fn find_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        let u = &mut self.updates;
        if u.checking || u.installing {
            return;
        }
        u.startup = None;
        u.checking = true;
        u.error = false;
        u.message.clear();
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async { latest() }).await;
            let _ = this.update(cx, |d, cx| {
                let u = &mut d.updates;
                u.checking = false;
                match result {
                    Ok(p) => {
                        u.manual_file = None;
                        if let Some(p) = &p {
                            log_event(&format!("Disponible {}", p.version))
                        } else {
                            log_event("Sin actualizaciones");
                            if manual {
                                u.message = "Lumen está al día.".into()
                            }
                        }
                        u.available = p;
                    }
                    Err(e) => {
                        log_event(&e);
                        u.message = e;
                        u.error = true
                    }
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub fn install_update(&mut self, cx: &mut Context<Self>) {
        let u = &mut self.updates;
        if u.checking || u.installing {
            return;
        }
        let Some(p) = u.available.clone() else { return };
        u.installing = true;
        u.progress = 0;
        u.error = false;
        u.message.clear();
        u.complete.store(0, Ordering::Relaxed);
        let progress = u.complete.clone();
        log_event(&format!("Descargando {}", p.version));
        cx.spawn(async move|this,cx|{
            let result=cx.background_executor().spawn(async move{prepare(&p,&progress).map(|path|(p,path))}).await;
            let _=this.update(cx,|d,cx|{
                d.updates.installing=false;
                let result=result.and_then(|(p,path)|{
                    if !p.signed {
                        d.updates.manual_file=Some(path);
                        d.updates.message="Descarga verificada con SHA-256. Esta versión requiere instalación manual.".into();
                        return Ok(())
                    }
                    if d.screen.is_some()||d.player.is_some(){
                        return Err("Detén la proyección y la reproducción antes de reiniciar.".to_string())
                    }
                    d.save();
                    launch_installer(&path,&p)?;
                    log_event("Instalación iniciada");
                    cx.quit();
                    Ok(())
                });
                if let Err(e)=result{log_event(&e);d.updates.message=e;d.updates.error=true}
                cx.notify()
            });
        }).detach()
    }
}

#[cfg(test)]
mod tests {
    use super::{package, verified};
    use serde_json::json;
    #[test]
    fn signed_msi_requires_matching_file_and_version() {
        // Test-only Tauri signer fixture for the four bytes "test".
        let key = super::decode(b"dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEM2NDUzMTY0RDhBREIyRTMKUldUanNxM1laREZGeHJmc3R3VDhTM3RrRXBaakk1MStobDF2di9zcFhlUG9OdWVqN21UWGgzNlcK").unwrap();
        let sig = concat!(
            "untrusted comment: signature from tauri secret key\n",
            "RUTjsq3YZDFFxh8cSPEwBgJviKvSl+8U5cCwca8ai+bxo2BR9+CcGG7T/KQ02YmNoQCoikPWh340xqFlhgJte2YyNbFbbfp1fwU=\n",
            "trusted comment: timestamp:1798681481\tfile:LUMEN-1.2.3-x64.msi\tversion:1.2.3\n",
            "wtJx6rPm6pxijTNY12LsBS+HOxa4ulpEoPCbZsw38mxEJD8gx+IJmiYBXrAm88m/JA/GSqpDfFEbRGyrObPeCw==\n"
        );
        let release = json!({"tag_name":"gpui-v1.2.3","draft":false,"prerelease":false,"body":" Cambios ","assets":[
            {"state":"uploaded","size":4,"name":"LUMEN-1.2.3-x64.msi","digest":format!("sha256:{}","a".repeat(64))},
            {"state":"uploaded","size":400,"name":"LUMEN-1.2.3-x64.msi.sig"}]});
        let mut p = package(serde_json::from_value(release).unwrap(), "1.0.0")
            .unwrap()
            .unwrap();
        assert!(p.signed);
        assert_eq!(p.notes, "Cambios");
        let path = std::env::temp_dir().join(format!("lumen-sign-{}", std::process::id()));
        std::fs::write(&path, b"test").unwrap();
        let check = |p: &super::Package| {
            super::check_signature(&std::fs::File::open(&path).unwrap(), p, &key, sig)
        };
        check(&p).unwrap();
        p.version.patch += 1;
        assert!(check(&p).is_err());
        p.version.patch -= 1;
        std::fs::write(&path, b"xxxx").unwrap();
        assert!(check(&p).is_err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn windows_handoff_restarts_only_after_success() {
        let dir = std::env::temp_dir().join(format!("Lumen test {}", std::process::id()));
        let updates = dir.join("Actualizaciones");
        std::fs::create_dir_all(&updates).unwrap();
        let path = updates.join("test.msi");
        std::fs::write(&path, b"abc").unwrap();
        let script =
            include_str!("install-update.ps1").replace("Start-Process", "Mock-LumenProcess");
        let mock = r#"
function Mock-LumenProcess {
    param($FilePath,$ArgumentList,[switch]$PassThru,[switch]$Wait,$WorkingDirectory)
    if ($FilePath -like '*msiexec.exe') {
        if (!$Wait -or !$PassThru -or !$ArgumentList.Contains($env:LUMEN_MSI)) {throw 'arguments'}
        return [pscustomobject]@{ExitCode=[int]$env:TEST_EXIT}
    }
    if ($FilePath -eq $env:LUMEN_PREVIOUS -and $ArgumentList -eq '--update-failed') { 'fallback' }
    elseif ($FilePath -like '*\Programs\Lumen\Lumen.exe') { 'updated' }
}
"#;
        for (code, digest, expected) in [
            ("0", true, "updated"),
            ("3010", true, "updated"),
            ("1603", true, "fallback"),
            ("0", false, "fallback"),
        ] {
            let out = std::process::Command::new(
                std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
                    .join("System32/WindowsPowerShell/v1.0/powershell.exe"),
            )
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                &format!("{mock}\n{script}"),
            ])
            .env("LUMEN_PARENT", "2147483647")
            .env("LUMEN_MSI", &path)
            .env(
                "LUMEN_HASH",
                if digest {
                    "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
                } else {
                    "bad"
                },
            )
            .env("LUMEN_PREVIOUS", dir.join("old.exe"))
            .env("TEST_EXIT", code)
            .output()
            .unwrap();
            assert_eq!(
                String::from_utf8_lossy(&out.stdout).trim(),
                expected,
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(dir.join("Lumen.log")).unwrap();
        std::fs::remove_dir(updates).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    #[ignore = "Descarga la última publicación estable de GitHub"]
    fn published_msi() {
        let data = super::fetch(super::API, 2 * 1024 * 1024, None).unwrap();
        let p = package(serde_json::from_slice(&data).unwrap(), "0.0.0")
            .unwrap()
            .unwrap();
        let dir = std::env::temp_dir().join(format!("lumen-release-{}", std::process::id()));
        let file = super::download(&p, &dir, &Default::default()).unwrap();
        assert!(verified(&file, &p).unwrap());
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn stable_msi_only() {
        let mut r = json!({"tag_name":"gpui-v1.10.0","draft":false,"prerelease":false,"assets":[{"state":"uploaded","size":3,"name":"LUMEN-1.10.0-x64.msi","digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}]});
        let parse =
            |r: &serde_json::Value, v| package(serde_json::from_value(r.clone()).unwrap(), v);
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
        assert!(parse(&r, "1.0.0").is_err());
    }
    #[test]
    fn update_errors_distinguish_check_from_download() {
        let dns = super::fetch_failure(Some(6), true);
        assert!(dns.contains("buscar actualizaciones") && dns.contains("resolver"));
        assert!(super::fetch_failure(Some(23), false).contains("descargar el archivo"));
    }
}
