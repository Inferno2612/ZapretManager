#![windows_subsystem = "windows"]
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};
use tauri::Manager;
const FILES: [&str; 4] = [
    "list-general-user.txt",
    "list-exclude-user.txt",
    "ipset-exclude-user.txt",
    "ipset-all.txt",
];
const LABELS: [&str; 13] = [
    "service_install",
    "service_remove",
    "service_status",
    "game_switch",
    "ipset_switch",
    "check_updates_switch",
    "youtube_ws_switch",
    "replace_active_fakes",
    "ipset_update",
    "hosts_update",
    "service_check_updates",
    "service_diagnostics",
    "run_tests",
];
const HASH: &str = "d684dd566ff286a4c4fc5615e06455058859f01e98142e2853468a9509ac3d70";
fn system(file: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join(file)
}
fn ps(script: &str, arg: &str) -> Result<String> {
    let out=Command::new(system("WindowsPowerShell/v1.0/powershell.exe")).current_dir(system("")).creation_flags(0x08000000).env("ZM_ARG",arg)
 .args(["-NoProfile","-NonInteractive","-Command",&format!("$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.Encoding]::UTF8; {script}")]).output()?;
    ensure!(
        out.status.success(),
        "PowerShell: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8_lossy(&out.stdout)
        .trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
        .to_owned())
}
const RAR: &str = "62967a19af4662d7acad3b1e3cdfb476b9a22d0567a154c050e4acd2bdd72f96";
// Only accept the exact official 2.0.0 RAR. Feed verified bytes, never reopen the source.
fn unpack_rar(data: &[u8], dest: &Path) -> Result<()> {
    ensure!(
        format!("{:x}", Sha256::digest(data)) == RAR,
        "Ожидается оригинальный RAR версии 2.0.0"
    );
    fs::create_dir(dest)?;
    use std::os::windows::fs::OpenOptionsExt;
    let copy = dest.join("release-verified.rar");
    let mut guard = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(1)
        .open(&copy)?;
    guard.write_all(data)?;
    guard.sync_all()?;
    drop(guard);
    let guard = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&copy)?;
    ensure!(
        format!("{:x}", Sha256::digest(fs::read(&copy)?)) == RAR,
        "Архив изменён"
    );
    let status = Command::new(system("tar.exe"))
        .creation_flags(0x08000000)
        .current_dir(dest)
        .args(["-xf", "release-verified.rar", "--strip-components", "1"])
        .output()?;
    drop(guard);
    fs::remove_file(copy)?;
    ensure!(
        status.status.success()
            && dest.join("service.bat").is_file()
            && dest.join("bin/winws2.exe").is_file()
            && strategies(dest)?.len() == 24,
        "Windows tar не распаковал RAR. Используйте ZIP. {}",
        String::from_utf8_lossy(&status.stderr)
    );
    Ok(())
}

fn trusted(hash: &str, ver: &str) -> Result<()> {
    if hash == HASH {
        return Ok(());
    }
    let found = ps(
        r#"$rel=Invoke-RestMethod ('https://api.github.com/repos/Flowseal/zapret-discord-youtube/releases/tags/'+$env:ZM_ARG) -TimeoutSec 20; $rel.assets | Where-Object {$_.name -like '*.zip'} | ForEach-Object {$_.digest}"#,
        ver,
    )?;
    ensure!(
        found.lines().any(|l| l == format!("sha256:{hash}")),
        "SHA-256 не совпадает с официальным ZIP релиза {ver}. Используйте архив из Assets."
    );
    Ok(())
}
fn strategies(dir: &Path) -> Result<Vec<String>> {
    let mut v = vec![];
    for f in fs::read_dir(dir)? {
        let p = f?.path();
        if p.extension().is_some_and(|x| x == "bat") {
            let n = p.file_stem().unwrap().to_string_lossy().to_string();
            if !n.to_lowercase().starts_with("service")
                && n.chars()
                    .all(|c| c.is_ascii_alphanumeric() || " _-().".contains(c))
            {
                v.push(n)
            }
        }
    }
    v.sort();
    Ok(v)
}
fn inspect(bytes: &[u8]) -> Result<(String, String)> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes))?;
    ensure!(zip.len() < 3000, "Слишком много файлов");
    let mut found = None;
    let mut size = 0u64;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i)?;
        size = size.saturating_add(f.size());
        ensure!(size < 300_000_000, "Превышен лимит распаковки");
        ensure!(
            !f.is_symlink()
                && f.enclosed_name().is_some()
                && !f.name().contains([':', '\\'])
                && !f.name().split('/').any(|x| x.ends_with([' ', '.'])),
            "Недопустимый путь в ZIP"
        );
        if f.name().rsplit('/').next() == Some("service.bat") {
            ensure!(
                found.is_none() && f.size() < 1_000_000,
                "Некорректный service.bat"
            );
            let prefix = f.name().strip_suffix("service.bat").unwrap().to_owned();
            let mut b = vec![];
            (&mut f).take(1_000_000).read_to_end(&mut b)?;
            let txt = String::from_utf8_lossy(&b);
            let ver = txt
                .lines()
                .find_map(|l| l.trim().strip_prefix("set \"LOCAL_VERSION="))
                .context("Нет LOCAL_VERSION")?
                .trim_end_matches('"');
            ensure!(
                !ver.is_empty()
                    && ver.len() < 40
                    && ver
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b".-".contains(&c)),
                "Неизвестная версия"
            );
            found = Some((prefix, ver.to_owned()))
        }
    }
    found.context("В ZIP нет service.bat")
}
fn extract(bytes: &[u8], dest: &Path, prefix: &str) -> Result<()> {
    fs::create_dir(dest)?;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes))?;
    for i in 0..zip.len() {
        let f = zip.by_index(i)?;
        let Some(rel) = f.name().strip_prefix(prefix) else {
            continue;
        };
        if rel.is_empty() {
            continue;
        }
        ensure!(
            !rel.starts_with('/') && !rel.split('/').any(|x| x == ".."),
            "Неверный путь"
        );
        let path = dest.join(rel);
        if f.is_dir() {
            fs::create_dir_all(path)?
        } else {
            fs::create_dir_all(path.parent().unwrap())?;
            let mut file = fs::File::create_new(path)?;
            let len = f.size();
            ensure!(
                std::io::copy(&mut f.take(len + 1), &mut file)? == len,
                "Размер файла не совпал"
            )
        }
    }
    ensure!(
        dest.join("service.bat").is_file()
            && dest.join("lists").is_dir()
            && dest.join("utils").is_dir()
            && ["winws.exe", "winws2.exe"]
                .iter()
                .any(|f| dest.join("bin").join(f).is_file())
            && !strategies(dest)?.is_empty(),
        "Неполная сборка Zapret"
    );
    Ok(())
}
fn migrate(old: &Path, new: &Path) -> Result<()> {
    for name in &FILES[..3] {
        let f = old.join("lists").join(name);
        if f.exists() {
            fs::copy(f, new.join("lists").join(name))?;
        }
    }
    for name in [
        "game_filter.enabled",
        "youtube_ws.enabled",
        "check_updates.enabled",
    ] {
        let f = old.join("utils").join(name);
        let to = new.join("utils").join(name);
        if f.exists() {
            fs::copy(f, to)?;
        } else if to.exists() {
            fs::remove_file(to)?
        }
    }
    let ip = old.join("lists/ipset-all.txt");
    if ip.is_file() {
        let to = new.join("lists/ipset-all.txt");
        let backup = new.join("lists/ipset-all.txt.backup");
        let prev = fs::read(&ip)?;
        if prev.is_empty() || prev.windows(13).any(|w| w == b"203.0.113.113") {
            fs::write(to, prev)?;
        } else if backup.exists() {
            fs::copy(backup, to)?;
        }
    }
    Ok(())
}
fn adapter(src: &str, n: usize, strategy: &str) -> Result<String> {
    ensure!((1..=13).contains(&n), "Неизвестная команда");
    let label = LABELS[n - 1];
    let mut out = String::new();
    let mut menu = false;
    let mut selected = false;
    for l in src.lines() {
        if l.trim_start().starts_with("set /p \"menu_choice=") {
            ensure!(
                !menu && src.lines().any(|s| s.trim() == format!(":{label}")),
                "Неизвестное меню"
            );
            out.push_str(&format!("goto {label}\r\n"));
            menu = true;
        } else if n == 1
            && !strategy.is_empty()
            && l.starts_with("set /p \"choice=Select option (0-!count!")
        {
            ensure!(
                !selected
                    && strategy
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b" _-().".contains(&c)),
                "Недопустимая стратегия"
            );
            out.push_str(&format!(
                "set \"file1={strategy}.bat\"\r\nset \"choice=1\"\r\n"
            ));
            selected = true;
        } else {
            out.push_str(l);
            out.push_str("\r\n")
        }
    }
    ensure!(
        menu && (n != 1 || strategy.is_empty() || selected),
        "Формат меню изменился. Откройте оригинал service.bat"
    );
    Ok(out.replace("goto menu\r\n", "exit /b\r\n"))
}
mod gui;
mod startup;
fn state() -> Result<Value> {
    let sc = Command::new(system("sc.exe"))
        .args(["query", "zapret"])
        .creation_flags(0x08000000)
        .output()?;
    ensure!(
        sc.status.success() || sc.status.code() == Some(1060),
        "Не удалось проверить службу: {}",
        sc.status
    );
    let running = String::from_utf8_lossy(&sc.stdout)
        .lines()
        .filter_map(|l| l.split_once(':'))
        .filter_map(|(_, v)| v.split_whitespace().next()?.parse::<u32>().ok())
        .nth(1)
        == Some(4);
    let key = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey(r"SYSTEM\CurrentControlSet\Services\zapret")
        .ok();
    let value = |name: &str| {
        key.as_ref()
            .and_then(|k| k.get_value::<String, _>(name).ok())
            .unwrap_or_default()
    };
    Ok(
        json!({"startMode":key.as_ref().and_then(|k| k.get_value::<u32,_>("Start").ok()),"login":startup::info(),"installed":sc.status.success(),"running":running,"strategy":value("zapret-discord-youtube"),"image":value("ImagePath")}),
    )
}

fn settings(dir: &Path) -> Value {
    let mode = |name: &str, default: &str| {
        let txt = fs::read_to_string(dir.join("utils").join(name)).unwrap_or_default();
        txt.lines()
            .find_map(|l| l.strip_prefix("mode="))
            .unwrap_or(default)
            .to_string()
    };
    let ip = fs::read_to_string(dir.join("lists/ipset-all.txt")).unwrap_or_default();
    json!([
        mode("game_filter.enabled", "disabled"),
        if ip.is_empty() {
            "any"
        } else if ip.contains("203.0.113.113/32") {
            "none"
        } else {
            "loaded"
        },
        if dir.join("utils/check_updates.enabled").exists() {
            "Вкл."
        } else {
            "Выкл."
        },
        mode("youtube_ws.enabled", "ws-disorder")
    ])
}
fn atomic(file: &Path, data: &[u8]) -> Result<()> {
    let tmp = file.with_extension("zm-tmp");
    let mut h = fs::File::create(&tmp)?;
    h.write_all(data)?;
    h.sync_all()?;
    drop(h);
    fs::rename(tmp, file)?;
    Ok(())
}
fn folder(config: &Value) -> Result<PathBuf> {
    let p = PathBuf::from(config["path"].as_str().context("Импортируйте ZIP")?);
    ensure!(p.join("service.bat").is_file(), "Папка сборки не найдена");
    Ok(p)
}
fn run(base: &Path, op: &str, arg: &str, n: usize) -> Result<Value> {
    fs::create_dir_all(base)?;
    let cfg = base.join("manager.json");
    let mut c: Value = if cfg.exists() {
        serde_json::from_slice(&fs::read(&cfg)?)?
    } else {
        json!({})
    };
    match op {
        "state" => return state(),
        "info" => {
            let mut data = state()?;
            data["config"] = c.clone();
            if let Ok(d) = folder(&c) {
                data["strategies"] = json!(strategies(&d)?);
                data["settings"] = settings(&d);
                data["more"] = gui::more(&d)?;
                data["bound"] = json!(data["image"]
                    .as_str()
                    .unwrap_or_default()
                    .to_lowercase()
                    .trim_start_matches('"')
                    .starts_with(&format!("{}\\bin\\", d.display()).to_lowercase()));
            }
            data.as_object_mut().unwrap().remove("image");
            return Ok(data);
        }
        "pick" => {
            return Ok(json!(rfd::FileDialog::new()
                .add_filter("Zapret ZIP / RAR", &["zip", "rar"])
                .pick_file()))
        }
        "releases" => {
            Command::new(system("../explorer.exe"))
                .arg("https://github.com/Flowseal/zapret-discord-youtube/releases/latest")
                .spawn()?;
        }
        "preview" | "import" => {
            let archive = Path::new(arg);
            ensure!(
                archive
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("zip") || x.eq_ignore_ascii_case("rar"))
                    && archive.is_file(),
                "Выберите ZIP релиза или RAR 2.0.0"
            );
            let mut b = vec![];
            fs::File::open(archive)?
                .take(100_000_001)
                .read_to_end(&mut b)?;
            ensure!(b.len() <= 100_000_000, "Архив больше 100 МБ");
            let hash = format!("{:x}", Sha256::digest(&b));
            let rar = hash == RAR;
            let (prefix, ver) = if rar {
                (String::new(), "2.0.0".to_string())
            } else {
                ensure!(!archive.extension().unwrap().eq_ignore_ascii_case("rar"),"Поддерживается только оригинальный RAR 2.0.0. Для других версий используйте ZIP.");
                let pair = inspect(&b)?;
                trusted(&hash, &pair.1)?;
                pair
            };
            if op == "preview" {
                return Ok(json!({"hash":hash,"version":ver}));
            }
            let root = if let Some(r) = c["root"].as_str().filter(|r| Path::new(r).is_dir()) {
                PathBuf::from(r)
            } else {
                let Some(r) = rfd::FileDialog::new()
                    .set_title("Папка для Zapret (локальный диск, латиница)")
                    .pick_folder()
                else {
                    return Ok(Value::Null);
                };
                let raw = r.to_string_lossy();
                ensure!(
                    raw.as_bytes().get(1) == Some(&b':')
                        && raw
                            .chars()
                            .all(|x| x.is_ascii_alphanumeric() || ":\\._- ".contains(x)),
                    "Выберите локальный путь латиницей без спецсимволов, например D:\\Apps"
                );
                r.join("ZapretManager")
            };
            fs::create_dir_all(&root).context("Выберите папку с правом записи")?;
            let id = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_millis();
            let dest = root.join(format!("v{ver}-{id}"));
            if rar {
                unpack_rar(&b, &dest)?
            } else {
                extract(&b, &dest, &prefix)?
            }
            if let Ok(old) = folder(&c) {
                migrate(&old, &dest)?;
                c["old"] = json!({"path":old,"ver":c["ver"]})
            }
            c["root"] = json!(root);
            c["ver"] = json!(ver);
            c["path"] = json!(dest);
            atomic(&cfg, &serde_json::to_vec(&c)?)?;
            return Ok(c);
        }
        "rollback" => {
            let old = c["old"].clone();
            folder(&old)?;
            c["old"] = json!({"path":c["path"],"ver":c["ver"]});
            c["path"] = old["path"].clone();
            c["ver"] = old["ver"].clone();
            atomic(&cfg, &serde_json::to_vec(&c)?)?;
        }
        "service" => return Ok(json!(gui::execute(&folder(&c)?, n, arg)?)),
        "hosts" => return gui::host_preview(),
        "progress" | "cancel" => return gui::progress(&folder(&c)?, op == "cancel"),
        "login" | "service_startup" => {
            ensure!(matches!(arg, "on" | "off"), "Неверный режим");
            if op == "login" {
                startup::app(arg == "on")?
            } else {
                startup::service(arg == "on")?
            }
        }
        "power" => {
            let verb = match arg {
                "start" => "Start-Service",
                "stop" => "Stop-Service",
                "restart" => "Restart-Service",
                _ => bail!("Неизвестная операция"),
            };
            ps(
                &format!(
                    r#"$p=Start-Process -FilePath "$PSHOME\powershell.exe" -ArgumentList '-NoProfile -NonInteractive -Command {verb} -Name zapret -ErrorAction Stop' -WindowStyle Hidden -PassThru -Wait -Verb RunAs; if ($p.ExitCode -ne 0) {{throw 'Windows Service Control Manager error'}}"#
                ),
                "",
            )?;
        }
        "open" => {
            Command::new(system("../explorer.exe"))
                .arg(folder(&c)?)
                .spawn()?;
        }
        "read" | "write" => {
            let f = folder(&c)?
                .join("lists")
                .join(FILES.get(n).context("Неизвестный список")?);
            if op == "read" {
                return Ok(json!(if f.exists() {
                    fs::read_to_string(f)?
                } else {
                    String::new()
                }));
            }
            ensure!(
                arg.len() < 10_000_000 && !arg.contains('\0'),
                "Проверьте список"
            );
            if f.exists() {
                fs::copy(&f, f.with_extension("txt.zm-backup"))?;
            }
            atomic(&f, arg.as_bytes())?
        }
        _ => bail!("Неизвестная команда"),
    }
    Ok(Value::Null)
}
static LOCK: Mutex<()> = Mutex::new(());
#[tauri::command]
async fn manager(
    app: tauri::AppHandle,
    op: String,
    arg: String,
    n: usize,
) -> Result<Value, String> {
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        if matches!(op.as_str(), "progress" | "cancel") {
            return run(&dir, &op, &arg, n).map_err(|e| e.to_string());
        }
        let _guard = LOCK
            .try_lock()
            .map_err(|_| "Дождитесь завершения операции")?;
        run(&dir, &op, &arg, n).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| e.to_string())?
}
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .on_window_event(|_, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if LOCK.try_lock().is_err() {
                    api.prevent_close()
                }
            }
        })
        .invoke_handler(tauri::generate_handler![manager])
        .run(tauri::generate_context!())
        .expect("Tauri");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archive() -> Result<()> {
        let Ok(file) = std::env::var("ZM_TEST_ZIP") else {
            return Ok(());
        };
        let bytes = fs::read(file)?;
        assert_eq!(format!("{:x}", Sha256::digest(&bytes)), HASH);
        let (prefix, v) = inspect(&bytes)?;
        assert_eq!(v, "2.0.0");
        let dest = std::env::temp_dir().join(format!("zm-test-{}", std::process::id()));
        extract(&bytes, &dest, &prefix)?;
        let src = fs::read_to_string(dest.join("service.bat"))?;
        for n in 1..=13 {
            let s = adapter(&src, n, "general (ALT3)")?;
            assert!(s.contains(&format!("goto {}\r\n", LABELS[n - 1])));
            if n == 1 {
                assert!(s.contains("file1=general (ALT3).bat"))
            }
        }
        gui::verify(&dest, &src)?;
        assert!(strategies(&dest)?.len() > 10);
        let new = dest.join("new");
        extract(&bytes, &new, &prefix)?;
        fs::write(dest.join("lists/list-general-user.txt"), "example.org")?;
        migrate(&dest, &new)?;
        assert_eq!(
            fs::read_to_string(new.join("lists/list-general-user.txt"))?,
            "example.org"
        );
        let root = dest.join("managed");
        fs::create_dir(&root)?;
        fs::write(
            dest.join("manager.json"),
            serde_json::to_vec(&json!({"root":root}))?,
        )?;
        let path = std::env::var("ZM_TEST_ZIP")?;
        let first = run(&dest, "import", &path, 0)?;
        run(&dest, "write", "example.org", 0)?;
        let second = run(&dest, "import", &path, 0)?;
        assert_ne!(first["path"], second["path"]);
        assert_eq!(run(&dest, "read", "", 0)?, "example.org");
        run(&dest, "rollback", "", 0)?;
        assert_eq!(run(&dest, "info", "", 0)?["config"]["path"], first["path"]);
        println!("{}", state()?);
        fs::remove_dir_all(dest)?;
        Ok(())
    }
    #[test]
    fn reject_unsafe() {
        assert!(inspect(b"not zip").is_err());
        assert!(adapter("set /p \"choice=Select option (0-!count!", 1, "&").is_err());
    }
}

#[cfg(test)]
mod rar_tests {
    use super::*;
    #[test]
    #[ignore]
    fn compare_archives() -> Result<()> {
        let file = PathBuf::from(std::env::var_os("ZM_TEST_RAR").context("ZM_TEST_RAR")?);
        let temp = std::env::temp_dir().join(format!("rar-test-{}", std::process::id()));
        unpack_rar(&fs::read(file)?, &temp)?;
        let zip = fs::read(std::env::var("ZM_TEST_ZIP")?)?;
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(zip))?;
        for i in 0..z.len() {
            let mut f = z.by_index(i)?;
            if !f.is_dir() {
                let p = temp.join(f.name().split_once('/').unwrap().1);
                let mut bytes = vec![];
                f.read_to_end(&mut bytes)?;
                ensure!(fs::read(p)? == bytes, "Разные файлы")
            }
        }
        fs::remove_dir_all(temp)?;
        Ok(())
    }
}
