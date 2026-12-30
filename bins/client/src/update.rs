//! Atualização automática pelas releases do GitHub (ver docs/UPDATE.md).
//! `build.sh` grava RC_VERSION e RC_ALVO no binário; sem eles (cargo run, testes) nada acontece.

const REPO: &str = "https://github.com/dddrux/rustcraft/releases";

/// ".../releases/tag/v123" -> 123
fn version_of(location: &str) -> Option<u64> { location.trim().rsplit_once("/tag/v")?.1.parse().ok() }

pub fn start() {
    let (Some(v), Some(id)) = (option_env!("RC_VERSION"), option_env!("RC_ALVO")) else { return };
    let Ok(v) = v.parse::<u64>() else { return };
    if std::env::var_os("RC_NO_UPDATE").is_some() { return }
    std::thread::spawn(move || os::update(v, id));
}

fn notify(t: String) {
    eprintln!("{t}");
    if let Ok(mut n) = rc_game::NOTICE.lock() { *n = Some(t) }
}

#[cfg(target_os = "android")]
mod os {
    use rc_platform::jni;
    pub fn update(current: u64, id: &str) {
        let Some(new) = jni::redirect_of(&format!("{}/latest", super::REPO)).and_then(|l| super::version_of(&l)) else { return };
        if new <= current { return }
        let url = format!("{}/download/v{new}/rustcraft-{id}.apk", super::REPO);
        super::notify(if jni::open_url(&url) { format!("Atualização v{new}: abra o APK baixado para instalar") } else { format!("Atualização v{new} disponível: {url}") });
    }
}

#[cfg(not(target_os = "android"))]
mod os {
    use std::{fs, io, path::Path, process::Command};

    fn curl(args: &[&str]) -> Option<String> {
        let o = Command::new("curl").args(["-s", "-f", "--connect-timeout", "5"]).args(args).output().ok()?;
        o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
    }

    /// Move `from` por cima de `to`. No Windows o executável em uso não pode ser trocado, só renomeado (.old).
    fn install(from: &Path, to: &Path) -> io::Result<()> {
        if from.is_dir() {
            fs::create_dir_all(to)?;
            for e in fs::read_dir(from)? { let e = e?; install(&e.path(), &to.join(e.file_name()))? }
            return Ok(());
        }
        if fs::rename(from, to).is_ok() { return Ok(()) }
        let mut old = to.as_os_str().to_owned(); old.push(".old");
        fs::rename(to, &old)?;
        fs::rename(from, to).inspect_err(|_| { let _ = fs::rename(&old, to); })
    }

    pub fn update(current: u64, id: &str) {
        let Ok(exe) = std::env::current_exe() else { return };
        let Some(dir) = exe.parent() else { return };
        for n in ["rc-client.exe.old", "rc-server.exe.old"] { let _ = fs::remove_file(dir.join(n)); }
        let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
        let latest = format!("{}/latest", super::REPO);
        let Some(new) = curl(&["--max-time", "10", "-o", null, "-w", "%{redirect_url}", &latest]).and_then(|l| super::version_of(&l)) else { return };
        if new <= current { return }
        let deb = cfg!(target_os = "linux") && exe.starts_with("/usr");
        let ext = if deb { "deb" } else if cfg!(windows) { "zip" } else { "tar.gz" };
        let name = format!("rustcraft-{id}.{ext}");
        // pasta do .deb é do sistema: baixa no temporário; a portátil baixa ao lado do jogo
        let work = if deb { std::env::temp_dir().join(format!("rustcraft-{}", std::process::id())) } else { dir.join(".update") };
        let _ = fs::remove_dir_all(&work);
        if fs::create_dir_all(work.join("x")).is_err() { return super::notify(format!("Atualização v{new}: sem permissão de escrita")) }
        super::notify(format!("Baixando atualização v{new}..."));
        let file = work.join(&name);
        let url = format!("{}/download/v{new}/{name}", super::REPO);
        if curl(&["-L", "--max-time", "600", "-o", &file.to_string_lossy(), &url]).is_none() {
            let _ = fs::remove_dir_all(&work);
            return super::notify(format!("Atualização v{new}: falha no download"));
        }
        if deb {   // pkexec pede a senha numa janela; recusado ou ausente, o arquivo fica para instalar à mão
            let ok = Command::new("pkexec").args(["apt-get", "install", "-y"]).arg(&file).status().is_ok_and(|s| s.success());
            if !ok { return super::notify(format!("Instale: sudo apt install {}", file.display())) }
        } else {
            let x = work.join("x");
            // tar do Linux e o tar.exe do Windows 10+ (que também abre zip)
            let ok = Command::new("tar").arg("-xf").arg(&file).arg("-C").arg(&x).status().is_ok_and(|s| s.success());
            if !ok || install(&x, dir).is_err() { return super::notify(format!("Atualização v{new}: falha ao instalar")) }
        }
        let _ = fs::remove_dir_all(&work);
        super::notify(format!("Atualização v{new} instalada: reinicie o jogo"));
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn instala_por_cima_e_preserva_o_resto() {
            let d = std::env::temp_dir().join(format!("rc-upd-{}", std::process::id()));
            let (a, b) = (d.join("novo"), d.join("jogo"));
            std::fs::create_dir_all(a.join("assets")).unwrap(); std::fs::create_dir_all(&b).unwrap();
            std::fs::write(a.join("assets/x"), "2").unwrap(); std::fs::write(b.join("options.txt"), "o").unwrap();
            super::install(&a, &b).unwrap();
            assert_eq!(std::fs::read_to_string(b.join("assets/x")).unwrap(), "2");
            assert!(b.join("options.txt").exists());
            std::fs::remove_dir_all(d).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn le_a_tag() {
        assert_eq!(super::version_of("https://github.com/a/b/releases/tag/v42\n"), Some(42));
        assert_eq!(super::version_of("https://github.com/a/b/releases"), None);
    }
}
