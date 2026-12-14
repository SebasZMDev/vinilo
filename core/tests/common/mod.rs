#![allow(dead_code)]
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicI64, Ordering};
use tempfile::TempDir;

/// Reloj de prueba: cada llamada devuelve una fecha un segundo mayor.
static RELOJ: AtomicI64 = AtomicI64::new(1_767_225_600); // 2026-01-01T00:00:00Z

fn fecha_siguiente() -> String {
    format!("{} +0000", RELOJ.fetch_add(1, Ordering::SeqCst))
}

pub fn git(dir: &Path, args: &[&str]) {
    let fecha = fecha_siguiente();
    let s = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_DATE", &fecha)
        .env("GIT_COMMITTER_DATE", &fecha)
        .status()
        .expect("git no disponible");
    assert!(s.success(), "git {:?} falló", args);
}

pub fn repo_temporal() -> TempDir {
    let d = tempfile::tempdir().unwrap();
    git(d.path(), &["init", "-q", "-b", "main"]);
    git(d.path(), &["config", "user.name", "Sebas"]);
    git(d.path(), &["config", "user.email", "sebas@example.com"]);
    git(d.path(), &["config", "commit.gpgsign", "false"]);
    d
}

pub fn commit(dir: &Path, msg: &str) {
    git(dir, &["commit", "-q", "--allow-empty", "-m", msg]);
}

