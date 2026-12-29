use super::*;
use winreg::{enums::*, RegKey};
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "ZapretManager";

fn command(exe: &Path) -> Result<String> {
    let path = exe
        .to_str()
        .context("Не удалось прочитать путь программы")?;
    ensure!(
        exe.is_absolute() && !path.contains('"'),
        "Некорректный путь приложения"
    );
    Ok(format!("\"{path}\""))
}

fn registered(key: &RegKey) -> Result<Option<String>> {
    match key.get_value::<String, _>(NAME) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn write_run(key: &RegKey, exe: &Path, enabled: bool) -> Result<()> {
    let path = command(exe)?;
    if enabled {
        ensure!(path.encode_utf16().count()<260,"Путь слишком длинный для автозапуска Windows. Установите программу в папку с коротким путём.");
        key.set_value(NAME, &path)?;
    } else if let Some(existing) = registered(key)? {
        ensure!(
            existing.to_lowercase() == path.to_lowercase(),
            "Автозапуск уже принадлежит другой копии менеджера. Обновите окно."
        );
        key.delete_value(NAME)?;
    }
    Ok(())
}

pub fn info() -> Value {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let entry = user
        .open_subkey(RUN)
        .ok()
        .and_then(|k| registered(&k).ok().flatten());
    let own = entry.as_ref().is_some_and(|s| {
        command(&std::env::current_exe().unwrap_or_default())
            .is_ok_and(|p| p.to_lowercase() == s.to_lowercase())
    });
    let blocked = user
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run")
        .and_then(|k| k.get_raw_value(NAME))
        .is_ok_and(|v| matches!(v.bytes.first(), Some(3 | 7)));
    json!({"enabled":own,"other":entry.is_some()&&!own,"blocked":blocked})
}

pub fn app(enabled: bool) -> Result<()> {
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?;
    write_run(&key, &std::env::current_exe()?, enabled)?;
    ensure!(
        info()["enabled"] == enabled,
        "Windows не сохранила параметр автозапуска"
    );
    Ok(())
}

pub fn service(enabled: bool) -> Result<()> {
    let s = state()?;
    ensure!(s["installed"] == true, "Сначала установите стратегию.");
    let image = s["image"].as_str().unwrap_or("").to_lowercase();
    ensure!(
        ["winws.exe", "winws2.exe"]
            .iter()
            .any(|name| image.starts_with('"')
                && image[1..]
                    .split('"')
                    .next()
                    .is_some_and(|path| path.ends_with(&format!("\\{name}")))
                || image
                    .split_whitespace()
                    .next()
                    .is_some_and(|path| path.ends_with(&format!("\\{name}")))),
        "Служба zapret принадлежит другой программе. Параметры не изменены."
    );
    let mode = if enabled { "auto" } else { "demand" };
    ps(
        &format!(
            r#"$p=Start-Process -FilePath "$env:SystemRoot\System32\sc.exe" -ArgumentList 'config zapret start= {mode}' -Verb RunAs -WindowStyle Hidden -PassThru -Wait; if ($p.ExitCode -ne 0) {{throw "sc.exe: $($p.ExitCode)"}}"#
        ),
        "",
    )?;
    ensure!(
        state()?["startMode"] == if enabled { 2 } else { 3 },
        "Windows не подтвердила смену режима службы"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quoting() {
        assert_eq!(
            command(Path::new(r"C:\Папка с пробелами\ZapretManager.exe")).unwrap(),
            r#""C:\Папка с пробелами\ZapretManager.exe""#
        );
        assert!(command(Path::new("test.exe")).is_err());
    }
    #[test]
    #[ignore]
    fn isolated_key() -> Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let path = format!("Software\\ZapretManagerRunTest-{}", std::process::id());
        ensure!(hkcu.open_subkey(&path).is_err(), "Test key exists");
        let (key, _) = hkcu.create_subkey(&path)?;
        let exe = std::env::current_exe()?;
        write_run(&key, &exe, true)?;
        assert_eq!(registered(&key)?, Some(command(&exe)?));
        assert!(write_run(&key, Path::new(r"C:\another.exe"), false).is_err());
        write_run(&key, &exe, false)?;
        assert_eq!(registered(&key)?, None);
        drop(key);
        hkcu.delete_subkey(path)?;
        Ok(())
    }
}
