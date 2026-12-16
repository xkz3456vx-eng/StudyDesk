//! Diagnostics et exécution bornée des CLI.
use semver::Version;
use serde_json::{Value, json};
use std::env;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

const LIMIT: u64 = 64 * 1024;
const TIMEOUT: Duration = Duration::from_secs(5);

enum Provider {
    Claude,
    Codex,
}

pub(crate) fn search_paths() -> Vec<PathBuf> {
    let path = env::var_os("PATH").unwrap_or_default();
    let mut dirs: Vec<_> = env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .collect();
    // Finder may omit shell-specific paths.
    if let Some(home) = env::home_dir() {
        dirs.push(home.join(".local/bin"));
    }
    dirs.extend([
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
    ]);
    #[cfg(unix)]
    dirs.retain(|dir| {
        use std::os::unix::fs::PermissionsExt;
        dir.metadata()
            .is_ok_and(|m| m.is_dir() && m.permissions().mode() & 0o002 == 0)
    });
    dirs
}

pub(crate) fn executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    path.is_file()
}

// Drain stdout concurrently to avoid deadlock on a full pipe. Never log raw
// status output, which can include a private account identifier.
pub(crate) fn run(command: &mut Command, timeout: Duration) -> io::Result<String> {
    run_input(command, timeout, None)
}

pub(crate) fn run_input(command: &mut Command, timeout: Duration, input: Option<&str>) -> io::Result<String> {
    let mut child = command
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() })
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let deadline = Instant::now() + timeout;
    if let Some(text) = input {
        // Ne pas placer le contenu scolaire dans les arguments visibles du processus.
        let mut stdin = child.stdin.take().unwrap();
        let data = text.to_owned();
        thread::spawn(move || { let _ = stdin.write_all(data.as_bytes()); });
    }
    let stdout = child.stdout.take().unwrap();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut text = String::new();
        let result = stdout
            .take(LIMIT + 1)
            .read_to_string(&mut text)
            .map(|_| text);
        let _ = sender.send(result);
    });
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return Err(io::Error::other("CLI"));
                }
                let output = receiver
                    .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    .map_err(|_| io::ErrorKind::TimedOut)??;
                return if output.len() as u64 > LIMIT {
                    Err(io::ErrorKind::InvalidData.into())
                } else {
                    Ok(output)
                };
            }
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(15)),
            result => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(result
                    .err()
                    .unwrap_or_else(|| io::ErrorKind::TimedOut.into()));
            }
        }
    }
}

fn probe(provider: Provider, dirs: &[PathBuf]) -> Value {
    let (name, binary, config, status_args) = match provider {
        Provider::Claude => (
            "Claude Code",
            "claude",
            "CLAUDE_CONFIG_DIR",
            &["auth", "status", "--json"][..],
        ),
        Provider::Codex => ("Codex", "codex", "CODEX_HOME", &["login", "status"][..]),
    };
    let report =
        |version: &str, status: &str| json!({"name": name, "version": version, "status": status});
    let Some(file) = dirs
        .iter()
        .map(|dir| dir.join(binary))
        .find(|path| executable(path))
    else {
        return report("", "CLI introuvable");
    };
    let (Ok(cwd), Ok(path)) = (tempfile::tempdir(), env::join_paths(dirs)) else {
        return report("", "Diagnostic impossible");
    };
    let invoke = |args: &[&str]| {
        let mut command = Command::new(&file);
        command
            .args(args)
            .current_dir(cwd.path())
            .env_clear()
            .env("PATH", &path)
            .env("TMPDIR", cwd.path());
        for key in ["HOME", "USER", "LOGNAME", config] {
            if let Some(value) = env::var_os(key) {
                command.env(key, value);
            }
        }
        run(&mut command, TIMEOUT)
    };
    let output = match invoke(&["--version"]) {
        Ok(stdout) => stdout,
        Err(e) if e.kind() == io::ErrorKind::TimedOut => return report("", "Délai dépassé"),
        Err(_) => return report("", "Diagnostic impossible"),
    };
    let Some(version) = output
        .split_whitespace()
        .find(|word| word.len() <= 64 && Version::parse(word).is_ok())
    else {
        return report("", "Version non reconnue");
    };
    let connected = match invoke(status_args) {
        Ok(stdout) => match provider {
            Provider::Codex => true,
            Provider::Claude => {
                serde_json::from_str::<Value>(&stdout).is_ok_and(|v| v["loggedIn"] == true)
            }
        },
        Err(e) if e.kind() == io::ErrorKind::TimedOut => return report(version, "Délai dépassé"),
        Err(_) => false,
    };
    report(
        version,
        if connected {
            "Session détectée"
        } else {
            "Connexion non confirmée"
        },
    )
}

pub fn diagnose() -> Value {
    let dirs = search_paths();
    thread::scope(|scope| {
        let claude = scope.spawn(|| probe(Provider::Claude, &dirs));
        let codex = probe(Provider::Codex, &dirs);
        json!([claude.join().unwrap(), codex])
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};

    #[test]
    fn only_status_and_version_are_exposed() {
        let dir = tempfile::tempdir().unwrap();
        let dirs = [dir.path().to_path_buf()];
        assert_eq!(probe(Provider::Claude, &dirs)["status"], "CLI introuvable");
        for name in ["codex", "claude"] {
            let path = dir.path().join(name);
            fs::write(
                &path,
                r#"#!/bin/sh
case "$*" in
  "--version") echo "1.2.3-beta.2 $PWD" ;;
  "login status") echo "privé" ;;
  "auth status --json") echo '{"loggedIn":false,"email":"privé"}' ;;
  *) exit 2 ;;
esac
"#,
            )
            .unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }
        assert_eq!(
            probe(Provider::Claude, &dirs),
            json!({"name":"Claude Code", "version":"1.2.3-beta.2", "status":"Connexion non confirmée"})
        );
        assert_eq!(
            probe(Provider::Codex, &dirs),
            json!({"name":"Codex", "version":"1.2.3-beta.2", "status":"Session détectée"})
        );
    }

    #[test]
    fn diagnostics_limit_time_and_output() {
        let mut sleep = Command::new("/bin/sleep");
        sleep.arg("2");
        assert_eq!(
            run(&mut sleep, Duration::from_millis(50))
                .unwrap_err()
                .kind(),
            io::ErrorKind::TimedOut
        );
        let mut flood = Command::new("/usr/bin/printf");
        flood.arg("%65537s").arg("a");
        assert!(run(&mut flood, TIMEOUT).is_err());
    }
}
