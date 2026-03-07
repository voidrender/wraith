use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::Command;

fn unit_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("~/.config"))
        .join("systemd/user")
}

fn service_path() -> PathBuf {
    unit_dir().join("wraith-random.service")
}

fn timer_path() -> PathBuf {
    unit_dir().join("wraith-random.timer")
}

fn wraith_binary() -> String {
    dirs::home_dir()
        .map(|h| h.join(".local/bin/wraith").to_string_lossy().into_owned())
        .unwrap_or_else(|| "wraith".into())
}

pub fn enable_timer(interval_minutes: u64) -> Result<()> {
    let dir = unit_dir();
    std::fs::create_dir_all(&dir)
        .with_context(|| format!("Failed to create {}", dir.display()))?;

    let service = format!(
        "[Unit]\n\
         Description=Wraith random wallpaper rotation\n\
         \n\
         [Service]\n\
         Type=oneshot\n\
         ExecStart={} --random\n",
        wraith_binary()
    );

    let timer = format!(
        "[Unit]\n\
         Description=Wraith wallpaper rotation timer\n\
         \n\
         [Timer]\n\
         OnActiveSec={}min\n\
         OnUnitActiveSec={}min\n\
         \n\
         [Install]\n\
         WantedBy=timers.target\n",
        interval_minutes, interval_minutes
    );

    std::fs::write(service_path(), service).context("Failed to write service unit")?;
    std::fs::write(timer_path(), timer).context("Failed to write timer unit")?;

    Command::new("systemctl")
        .args(["--user", "daemon-reload"])
        .status()
        .context("Failed to reload systemd")?;

    Command::new("systemctl")
        .args(["--user", "enable", "--now", "wraith-random.timer"])
        .status()
        .context("Failed to enable timer")?;

    Ok(())
}

pub fn disable_timer() -> Result<()> {
    let _ = Command::new("systemctl")
        .args(["--user", "disable", "--now", "wraith-random.timer"])
        .status();

    let _ = std::fs::remove_file(service_path());
    let _ = std::fs::remove_file(timer_path());

    let _ = Command::new("systemctl")
        .args(["--user", "daemon-reload"])
        .status();

    Ok(())
}

pub fn sync_timer(interval_minutes: u64) -> Result<()> {
    if interval_minutes == 0 {
        disable_timer()
    } else {
        enable_timer(interval_minutes)
    }
}
