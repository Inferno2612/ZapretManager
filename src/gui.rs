use super::*;
const OUT: &str = "utils/manager-output.log";
const STOP: &str = "utils/manager-stop.flag";
fn inputs(d: &Path) -> Result<Vec<String>> {
    let mut v = Vec::new();
    for item in fs::read_dir(d.join("bin"))? {
        let p = item?.path();
        let n = p.file_name().unwrap().to_string_lossy();
        if n.ends_with(".bin") && !n.starts_with("ACTIVE_") && p.is_file() {
            v.push(n.to_string())
        }
    }
    v.sort();
    Ok(v)
}
pub fn more(d: &Path) -> Result<Value> {
    let game = fs::read_to_string(d.join("utils/game_filter.enabled")).unwrap_or_default();
    let range = |t: &str| {
        game.lines()
            .find_map(|l| l.strip_prefix(t))
            .unwrap_or("1024-65535")
            .to_owned()
    };
    let files = inputs(d)?;
    let active = |name: &str| {
        let bytes = fs::read(d.join("bin").join(name)).ok()?;
        files
            .iter()
            .find(|f| fs::read(d.join("bin").join(f)).is_ok_and(|b| b == bytes))
            .cloned()
    };
    let src = fs::read_to_string(d.join("service.bat"))?;
    let modes = src
        .lines()
        .filter_map(|l| {
            l.trim()
                .strip_prefix("call :youtube_ws_mode ")?
                .split_whitespace()
                .next()
        })
        .collect::<Vec<_>>();
    Ok(
        json!({"tcp":range("tcp="),"udp":range("udp="),"modes":modes,"files":files,"active":[active("ACTIVE_DISCORD_UDP.bin"),active("ACTIVE_GAME_UDP.bin")]}),
    )
}
fn range(s: &str) -> Result<()> {
    ensure!(
        s.len() <= 200
            && s.bytes()
                .all(|b| b.is_ascii_digit() || b == b',' || b == b'-'),
        "Укажите порты через запятую"
    );
    for part in s.split(',') {
        let (a, b) = part.split_once('-').unwrap_or((part, part));
        ensure!(
            !a.starts_with('0') && !b.starts_with('0') && a.parse::<u16>()? <= b.parse::<u16>()?,
            "Допустимы порты 1–65535 и диапазоны по возрастанию"
        )
    }
    Ok(())
}
fn fetch(name: &str) -> Result<String> {
    let out=Command::new(system("curl.exe")).creation_flags(0x08000000).args(["-q","-fsS","--max-time","90","--max-filesize","10000000",&format!("https://raw.githubusercontent.com/Flowseal/zapret-discord-youtube/refs/heads/main/.service/{name}")]).output()?;
    ensure!(
        out.status.success() && !out.stdout.is_empty(),
        "Не удалось загрузить {name}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8(out.stdout)?
        .trim_start_matches('\u{feff}')
        .trim()
        .to_owned())
}
fn lines(data: &str, hosts: bool) -> Result<String> {
    let mut out = String::new();
    for l in data.lines() {
        let text = l.split('#').next().unwrap().trim();
        if text.is_empty() {
            continue;
        }
        let mut t = text.split_whitespace();
        let ip = t.next().unwrap();
        if hosts {
            ip.parse::<std::net::IpAddr>()?;
            let domains = t.collect::<Vec<_>>();
            ensure!(
                !domains.is_empty()
                    && domains.iter().all(|s| s
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))),
                "Недопустимая запись hosts"
            );
        } else {
            let (ip, mask) = ip.split_once('/').unwrap_or((ip, "32"));
            let addr = ip.parse::<std::net::IpAddr>()?;
            ensure!(
                mask.parse::<u8>()? <= if addr.is_ipv4() { 32 } else { 128 } && t.next().is_none(),
                "Некорректный IPSet"
            )
        }
        out.push_str(text);
        out.push_str("\r\n")
    }
    ensure!(!out.is_empty(), "Пустой ответ");
    Ok(out)
}
fn merge(old: &[u8], entries: &str) -> Result<Vec<u8>> {
    let head = "# BEGIN Zapret Manager";
    let tail = "# END Zapret Manager";
    let mut next = Vec::new();
    let mut inside = false;
    for l in old.split_inclusive(|b| *b == 10) {
        let trimmed = String::from_utf8_lossy(l);
        if trimmed.trim() == head {
            ensure!(!inside, "Повтор маркера hosts");
            inside = true
        } else if trimmed.trim() == tail {
            ensure!(inside, "Не найден начальный маркер hosts");
            inside = false
        } else if !inside {
            next.extend_from_slice(l)
        }
    }
    ensure!(!inside, "Не найден конечный маркер hosts");
    if !next.is_empty() && !next.ends_with(b"\n") {
        next.extend_from_slice(b"\r\n")
    }
    next.extend_from_slice(format!("{head}\r\n{entries}{tail}\r\n").as_bytes());
    Ok(next)
}
fn put_hosts(d: &Path, request: &Value) -> Result<String> {
    let f = system("drivers/etc/hosts");
    let old = fs::read(&f)?;
    let digest = format!("{:x}", Sha256::digest(&old));
    ensure!(
        request["digest"] == digest,
        "Файл изменился. Обновите предпросмотр."
    );
    let entries = lines(request["entries"].as_str().unwrap_or(""), true)?;
    ensure!(request["entries"] == entries, "Проверьте записи hosts");
    let next = merge(&old, &entries)?;
    if next == old {
        return Ok("Файл уже актуален".into());
    }
    let checksum = format!("{:x}", Sha256::digest(&next));
    atomic(&d.join("utils/manager-hosts.txt"), &next)?;
    let script = format!(
        r#"$ErrorActionPreference='Stop'
$p="$env:SystemRoot\System32\drivers\etc\hosts"
$f=Join-Path $PSScriptRoot 'manager-hosts.txt'
if ((Get-FileHash -LiteralPath $p).Hash -ne '{digest}' -or (Get-FileHash -LiteralPath $f).Hash -ne '{checksum}') {{throw 'hosts changed'}}
Copy-Item -LiteralPath $p -Destination ($p+'.zm-backup') -Force
[IO.File]::WriteAllBytes($p,[IO.File]::ReadAllBytes($f))
"#
    );
    worker(d, "", &script, true)?;
    ensure!(fs::read(f)? == next, "Не удалось обновить hosts");
    Ok("Файл hosts обновлён. Копия сохранена рядом в hosts.zm-backup.".into())
}
pub fn execute(d: &Path, n: usize, arg: &str) -> Result<String> {
    let v: Value = serde_json::from_str(arg)?;
    let key = v["value"].as_str().unwrap_or("");
    let utils = d.join("utils");
    let ip = d.join("lists/ipset-all.txt");
    let bak = d.join("lists/ipset-all.txt.backup");
    match n {
        1 | 2 | 3 | 12 => {
            if n == 1 {
                ensure!(
                    strategies(d)?.iter().any(|s| s == key),
                    "Выберите стратегию"
                )
            }
            let script = batch(&fs::read_to_string(d.join("service.bat"))?, n, key, &v)?;
            return worker(
                d,
                &script,
                "",
                n != 3
                    && (n != 12
                        || ["tcp", "driver", "remove", "cache"]
                            .iter()
                            .any(|&k| v[k] == true)),
            );
        }
        4 => {
            let tcp = v["tcp"].as_str().unwrap_or("");
            let udp = v["udp"].as_str().unwrap_or("");
            range(tcp)?;
            range(udp)?;
            ensure!(
                matches!(key, "disabled" | "all" | "tcp" | "udp"),
                "Неверный режим"
            );
            atomic(
                &utils.join("game_filter.enabled"),
                format!("mode={key}\r\ntcp={tcp}\r\nudp={udp}\r\n").as_bytes(),
            )?;
        }
        5 => {
            let current = settings(d);
            if current[1] == key {
                return Ok("Режим уже установлен".into());
            }
            if current[1] == "loaded" {
                atomic(&bak, &fs::read(&ip)?)?
            }
            let data = match key {
                "loaded" => {
                    fs::read(bak).context("Нет сохранённого IPSet. Сначала обновите список.")?
                }
                "none" => b"203.0.113.113/32\r\n".to_vec(),
                "any" => vec![],
                _ => bail!("Неверный режим"),
            };
            atomic(&ip, &data)?;
        }
        6 => {
            let f = utils.join("check_updates.enabled");
            if key == "on" {
                atomic(&f, b"ENABLED\r\n")?
            } else if f.exists() {
                fs::remove_file(f)?
            }
        }
        7 => {
            let m = more(d)?;
            ensure!(
                m["modes"].as_array().unwrap().iter().any(|i| i == key),
                "Неверный режим"
            );
            atomic(
                &utils.join("youtube_ws.enabled"),
                format!("mode={key}\r\n").as_bytes(),
            )?;
        }
        8 => {
            ensure!(inputs(d)?.iter().any(|s| s == key), "Неизвестный файл");
            let target = match v["target"].as_u64() {
                Some(0) => "ACTIVE_DISCORD_UDP.bin",
                Some(1) => "ACTIVE_GAME_UDP.bin",
                _ => bail!("Неизвестная цель"),
            };
            let f = d.join("bin").join(target);
            if f.exists() {
                fs::copy(&f, f.with_extension("bin.bak"))?;
            }
            atomic(&f, &fs::read(d.join("bin").join(key))?)?;
            return Ok(format!("{target} ← {key}"));
        }
        9 => {
            let data = lines(&fetch("ipset-service.txt")?, false)?;
            fs::copy(&ip, ip.with_extension("txt.zm-backup"))?;
            atomic(&ip, data.as_bytes())?;
            return Ok(format!(
                "Загружено записей: {}. Режим IPSet — loaded.",
                data.lines().count()
            ));
        }
        10 => return put_hosts(d, &v),
        11 => {
            return Ok(format!(
                "Последняя версия Flowseal: {}",
                fetch("version.txt")?
            ))
        }
        13 => {
            ensure!(
                state()?["installed"] == false,
                "Перед тестами удалите службу Zapret."
            );
            let test = tests_ps(d, &v)?;
            let _ = fs::remove_file(d.join(STOP));
            return worker(d, "", &test, true);
        }
        _ => bail!("Неизвестная операция"),
    }
    Ok("Настройки сохранены. Для применения к установленной службе переустановите её с нужной стратегией.".into())
}
pub fn host_preview() -> Result<Value> {
    let old = fs::read(system("drivers/etc/hosts"))?;
    let entries = lines(&fetch("hosts")?, true)?;
    let next = merge(&old, &entries)?;
    Ok(
        json!({"digest":format!("{:x}",Sha256::digest(old.as_slice())),"entries":entries,"changed":old!=next,"preview":String::from_utf8_lossy(&next)}),
    )
}
pub fn progress(d: &Path, stop: bool) -> Result<Value> {
    if stop {
        fs::write(d.join(STOP), b"stop")?;
    }
    let bytes = fs::read(d.join(OUT)).unwrap_or_default();
    Ok(json!(String::from_utf8_lossy(
        &bytes[bytes.len().saturating_sub(10000)..]
    )))
}

fn replace_span(src: &mut String, from: &str, to: &str, body: &str) -> Result<()> {
    let a = src.find(from).context("Неподдерживаемый формат сборки")?;
    let b = a + src[a..].find(to).context("Граница блока не найдена")?;
    src.replace_range(a..b, body);
    Ok(())
}
pub fn batch(src: &str, n: usize, strat: &str, opts: &Value) -> Result<String> {
    ensure!(matches!(n, 1 | 2 | 3 | 12), "Неверный раздел");
    let mut src = adapter(src, n, if n == 1 { strat } else { "" })?;
    if n == 1 && opts["automatic"] == false {
        ensure!(
            src.contains("start= auto"),
            "Версия установщика службы изменилась. Ручной режим не поддерживается."
        );
        src = src.replacen("start= auto", "start= demand", 1);
    }
    let label = LABELS[n - 1];
    replace_span(
        &mut src,
        "set \"menu_choice=null\"",
        ":: LOAD USER LISTS",
        &format!("goto {label}\r\n\r\n"),
    )?;
    if opts["tcp"] != true {
        replace_span(
            &mut src,
            "    call :PrintYellow \"[?] TCP timestamps are disabled.",
            ":: AdguardSvc.exe",
            "    call :PrintYellow \"TCP timestamps are disabled\"\r\n)\r\n",
        )?;
    }
    if opts["driver"] != true {
        replace_span(
            &mut src,
            "    call :PrintYellow \"[?] winws2.exe is not running",
            ":: Conflicting bypasses",
            "    call :PrintYellow \"WinDivert is active without winws2.exe\"\r\n)\r\n",
        )?;
    }
    let mut out = String::new();
    for l in src.lines() {
        let t = l.trim();
        let lower = t.to_lowercase();
        let line = if lower == "pause"
            || lower == "cls"
            || lower.starts_with("timeout /")
            || lower.starts_with("chcp ")
        {
            "rem GUI"
        } else if lower.starts_with("set /p ") {
            if lower.contains("remove these conflicting services") && opts["remove"] == true
                || lower.contains("clear the discord cache") && opts["cache"] == true
            {
                "set \"CHOICE=Y\""
            } else {
                "set \"CHOICE=N\""
            }
        } else if t.starts_with("powershell -NoProfile -Command \"Write-Host") {
            if t.ends_with("Green\"") {
                "echo [OK] %~1"
            } else if t.ends_with("Red\"") {
                "echo [ERR] %~1"
            } else {
                "echo [WARN] %~1"
            }
        } else {
            l
        };
        out.push_str(line);
        out.push_str("\r\n");
    }
    // Use delayed expansion for messages containing cmd metacharacters.
    for tag in ["OK", "ERR", "WARN"] {
        out = out.replace(
            &format!("echo [{tag}] %~1"),
            &format!("set \"zmmsg=%~1\"\r\necho [{tag}] !zmmsg!"),
        );
    }
    Ok(out)
}
pub fn tests_ps(d: &Path, v: &Value) -> Result<String> {
    let mut t = fs::read_to_string(d.join("utils/test zapret.ps1"))?;
    let files = strategies(d)?;
    let selected = v["selected"].as_array().context("Выберите стратегии")?;
    ensure!(
        !selected.is_empty() && selected.len() <= files.len(),
        "Выберите стратегии"
    );
    let mut choices = vec![];
    for s in selected {
        let name = s.as_str().unwrap_or("");
        ensure!(files.iter().any(|n| n == name), "Нет стратегии");
        let content = fs::read_to_string(d.join(format!("{name}.bat")))?;
        ensure!(
            content.contains("start \"zapret: %~n0\" /min "),
            "Неподдерживаемая команда запуска {name}"
        );
        choices.push(format!("'{name}.bat'"))
    }
    let mode = match v["value"].as_str() {
        Some("standard") => "standard",
        Some("dpi") => "dpi",
        _ => bail!("Выберите режим"),
    };
    replace_span(
        &mut t,
        "function Wait-AnyKey",
        "trap {",
        "function Wait-AnyKey { param($message) }\r\n",
    )?;
    replace_span(
        &mut t,
        "function Read-TestType",
        "while ($true) {\n    $globalResults",
        "",
    )
    .or_else(|_| {
        replace_span(
            &mut t,
            "function Read-TestType",
            "while ($true) {\r\n    $globalResults",
            "",
        )
    })?;
    replace_span(&mut t,"$testType = Read-TestType","if ($testType -eq 'dpi')",&format!("$testType = '{mode}'\r\n$selectedNames=@({})\r\n$batFiles=@($batFiles | Where-Object {{ $selectedNames -contains $_.Name }})\r\n",choices.join(",")))?;
    ensure!(
        t.contains("foreach ($file in $batFiles) {")
            && t.contains("$($file.FullName)")
            && t.contains("finally {")
            && !t.contains("Read-Host"),
        "Версия тестов не поддерживается"
    );
    // The upstream Pages host may be unavailable when tests start.
    if mode == "dpi" {
        replace_span(
            &mut t,
            "function Get-DpiSuite {",
            "function Build-DpiTargets",
            r#"function Get-DpiSuite {
    $urls = @('https://hyperion-cs.github.io/dpi-checkers/ru/tcp-16-20/suite.v2.json','https://raw.githubusercontent.com/hyperion-cs/dpi-checkers/main/ru/tcp-16-20/suite.v2.json')
    foreach ($url in $urls) {
        try {
            $json = & "$env:SystemRoot\System32\curl.exe" -q -fsS --max-time 10 $url 2>$null
            if ($LASTEXITCODE -ne 0) { continue }
            $items = @(($json -join ' ') | ConvertFrom-Json -ErrorAction Stop | ForEach-Object { $_ } | Where-Object { $_.host -match '^[a-z0-9][a-z0-9.-]{1,250}\.[a-z]{2,63}$' })
            if ($items.Count -gt 0 -and $items.Count -le 100) {
                Write-Host "[INFO] DPI suite: $url"
                return $items
            }
        } catch { Write-Host "[WARN] $($_.Exception.Message)" }
    }
    return @()
}
"#,
        )?;
        t=t.replace("$payloadFile = New-TemporaryFile","$payloadFile = [System.IO.Path]::GetTempFileName()")
          .replace("$dpiTargets = @(Build-DpiTargets -CustomHost $dpiCustomHost)","$dpiTargets = @(Build-DpiTargets -CustomHost $dpiCustomHost)\r\n    if (!$dpiTargets.Count) { Write-Host '[ERROR] DPI target list unavailable'; exit 1 }");
    }

    t=t.replace("-WindowStyle Minimized","-WindowStyle Hidden")
 .replace("$($file.FullName)","$($zmBatch)")
 .replace("foreach ($file in $batFiles) {",r#"foreach ($file in $batFiles) {
 if(Test-Path -LiteralPath (Join-Path $utilsDir 'manager-stop.flag')){Write-Host '[STOP]'; break}
 $zmBatch=Join-Path $targetDir 'service-manager-run.bat'
 $batch=[IO.File]::ReadAllText($file.FullName).Replace('start "zapret: %~n0" /min ','start "zapret: %~n0" /b ')
 [IO.File]::WriteAllText($zmBatch,$batch,(New-Object Text.UTF8Encoding($false)))
"#)
 .replace("Write-Host \"[ERROR] An error occurred","Write-Host $_.Exception.Message\r\n    Write-Host \"[ERROR] An error occurred");
    Ok(t)
}
fn worker(d: &Path, batch: &str, script: &str, elevate: bool) -> Result<String> {
    let path = d.to_str().context("Путь")?;
    ensure!(
        !elevate
            || path.as_bytes().get(1) == Some(&b':')
                && path
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || ":\\._- ".contains(c)),
        "Путь сборки должен быть латиницей"
    );
    let out = d.join(OUT);
    fs::write(&out, [])?;
    let psfile = d.join("utils/manager-task.ps1");
    let bat = d.join("service-manager.bat");
    let payload = if !script.is_empty() {
        fs::write(
            &psfile,
            format!("\u{feff}[Console]::OutputEncoding=[Text.Encoding]::UTF8\r\n{script}"),
        )?;
        r#""%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "%~dp0utils\manager-task.ps1" >"%~dp0utils\manager-output.log" 2>&1 <nul"#.to_owned()
    } else {
        format!("call :gui admin >\"%~dp0utils\\manager-output.log\" 2>&1 <nul\r\nexit /b 0\r\n:gui\r\n{batch}")
    };
    fs::write(
        &bat,
        format!("@echo off\r\ncd /d \"%~dp0\"\r\nchcp 65001 >nul\r\n{payload}\r\n"),
    )?;
    let res = if !elevate {
        Command::new(system("cmd.exe"))
            .current_dir(d)
            .creation_flags(0x08000000)
            .args(["/d", "/c", "service-manager.bat", "admin"])
            .output()
            .map(|o| o.status.code().unwrap_or(1).to_string())
            .map_err(anyhow::Error::from)
    } else {
        ps(
            r#"$p=Start-Process -FilePath "$env:SystemRoot\System32\cmd.exe" -ArgumentList ('/d /s /c ""'+$env:ZM_ARG+'\service-manager.bat" admin"') -WindowStyle Hidden -WorkingDirectory $env:ZM_ARG -Verb RunAs -PassThru; $p.WaitForExit(); $p.ExitCode"#,
            path,
        )
    };
    for f in [bat, psfile, d.join("service-manager-run.bat"), d.join(STOP)] {
        let _ = fs::remove_file(f);
    }
    let code = res?;
    let bytes = fs::read(out)?;
    let text = String::from_utf8_lossy(&bytes).trim().to_owned();
    let _ = fs::remove_file(d.join(OUT));
    ensure!(code == "0", "Код {code}\n{text}");
    Ok(text)
}

#[cfg(test)]
pub fn verify(d: &Path, src: &str) -> Result<()> {
    let fake = more(d)?;
    assert_eq!(fake["modes"].as_array().unwrap().len(), 4);
    for n in [1, 2, 3, 12] {
        let body = batch(src, n, "general", &json!({}))?;
        if n == 1 {
            assert!(body.contains("start= auto"));
            let manual = batch(src, n, "general", &json!({"automatic":false}))?;
            assert!(manual.contains("start= demand") && !manual.contains("start= auto"));
        }
        assert!(!body.contains("set /p ") && !body.lines().any(|l| l.trim() == "pause"));
        if n == 3 || n == 12 {
            let output = worker(d, &body, "", false)?;
            if n == 3 {
                assert!(
                    output.contains("Bypass (winws2.exe)"),
                    "status output missing: {output}"
                )
            } else {
                let count = output
                    .lines()
                    .filter(|s| {
                        s.starts_with("[OK]") || s.starts_with("[WARN]") || s.starts_with("[ERR]")
                    })
                    .count();
                println!("Diagnostic checks: {count}");
                assert!(count >= 10, "Diagnostic incomplete: {output}")
            }
        }
        if n == 12 {
            assert!(
                !body.contains("Attempting to delete WinDivert")
                    && !body.contains("timestamps=enabled > nul 2>&1\r\n    if")
            )
        }
    }
    let mock = worker(
        d,
        "",
        r#"Write-Host '[1/1] general.bat'
 Write-Host 'general.bat : HTTP OK: 1, ERR: 0, UNSUP: 0, Ping OK: 1, Fail: 0'
 Write-Host 'Best strategy: general.bat'"#,
        false,
    )?;
    assert!(
        mock.contains("Best strategy: general.bat"),
        "Test transport: {mock}"
    );
    let all = strategies(d)?;
    for mode in ["standard", "dpi"] {
        let t = tests_ps(d, &json!({"selected":all,"value":mode}))?;
        let p = d.join("utils/check.ps1");
        fs::write(&p, &t)?;
        ps(
            r#"$err=$null;[void][Management.Automation.Language.Parser]::ParseFile($env:ZM_ARG,[ref]$null,[ref]$err);if($err){throw ($err|Out-String)}"#,
            p.to_str().unwrap(),
        )?;
    }
    for (n, val) in [
        (4, json!({"value":"tcp","tcp":"80,443","udp":"500-900"})),
        (5, json!({"value":"any"})),
        (5, json!({"value":"loaded"})),
        (5, json!({"value":"none"})),
        (6, json!({"value":"off"})),
        (7, json!({"value":"ws-fake"})),
        (8, json!({"value":fake["files"][0],"target":1})),
    ] {
        execute(d, n, &val.to_string())?;
    }
    assert_eq!(settings(d), json!(["tcp", "none", "Выкл.", "ws-fake"]));
    assert!(range("80&dir").is_err());
    assert!(range("65537").is_err());
    let data = lines("127.0.0.1 example.org", true)?;
    let a = merge(b"local\n", &data)?;
    assert_eq!(merge(&a, &data)?, a);
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore]
fn release_data() -> Result<()> {
    let path = PathBuf::from(std::env::var("ZM_DATA_DIR")?);
    let hosts = lines(&fs::read_to_string(path.join("check-hosts"))?, true)?;
    let ipset = lines(
        &fs::read_to_string(path.join("check-ipset-service.txt"))?,
        false,
    )?;
    println!(
        "hosts {} ipset {}",
        hosts.lines().count(),
        ipset.lines().count()
    );
    let old = fs::read(system("drivers/etc/hosts"))?;
    let new = merge(&old, &hosts)?;
    assert_eq!(merge(&new, &hosts)?, new);
    Ok(())
}
