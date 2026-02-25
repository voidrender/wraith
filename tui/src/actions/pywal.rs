use anyhow::{bail, Context, Result};
use std::path::Path;
use std::process::{Command, Stdio};

pub fn generate_colors(wallpaper: &Path, light_mode: bool) -> Result<()> {
    let mut cmd = Command::new("wal");
    cmd.arg("-i")
        .arg(wallpaper)
        .arg("-n")
        .arg("-q")
        .arg("-e")
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    if light_mode {
        cmd.arg("-l");
    }

    let status = cmd.status().context("Failed to run pywal (wal)")?;

    if !status.success() {
        bail!("wal exited with status: {}", status);
    }
    Ok(())
}
