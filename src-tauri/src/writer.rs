use crate::writer_paths::{library, program};
use std::io;
use std::process::Command;

pub fn command() -> io::Result<Command> {
    let exe = std::env::current_exe()?;
    // Les tests unitaires sont des exécutables Cargo distincts.
    #[cfg(test)]
    let exe = exe
        .ancestors()
        .find(|dir| dir.ends_with("debug") || dir.ends_with("release"))
        .ok_or_else(|| io::Error::other(crate::writer_paths::ABSENT))?
        .join("studydesk");
    let program = program(&exe)?;
    library(&program)?;
    let worker = exe.with_file_name("studydesk-writer");
    if !worker.is_file() {
        return Err(io::Error::other(
            "Processus Writer absent du paquet StudyDesk.",
        ));
    }
    let mut cmd = Command::new(worker);
    cmd.env_clear();
    #[cfg(target_os = "linux")]
    {
        let paths = [program.clone(), program.join("../../x86_64-linux-gnu")];
        cmd.env(
            "LD_LIBRARY_PATH",
            std::env::join_paths(paths).map_err(io::Error::other)?,
        );
    }
    if cfg!(debug_assertions) {
        cmd.env("STUDYDESK_OFFICE_DIR", &program);
    }
    Ok(cmd)
}
