mod actions;
mod app;
mod config;
mod theme;
mod ui;

use anyhow::Result;
use clap::Parser;
use std::path::{Path, PathBuf};

use rand::Rng;

use actions::{palette, reload, template, wallpaper};
use config::Config;

#[derive(Parser)]
#[command(name = "wraith", about = "Lightweight Hyprland theme manager")]
struct Cli {
    /// Apply a wallpaper and run the full theme pipeline
    #[arg(long)]
    apply: Option<PathBuf>,

    /// Cycle to the next wallpaper
    #[arg(long)]
    next_wallpaper: bool,

    /// Cycle to the previous wallpaper
    #[arg(long)]
    prev_wallpaper: bool,

    /// Apply a random wallpaper and run the full theme pipeline
    #[arg(long)]
    random: bool,

    /// Reload all themed applications
    #[arg(long)]
    reload: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = Config::load()?;

    if let Some(path) = cli.apply {
        return run_apply_pipeline(&path, &config);
    }

    if cli.next_wallpaper {
        let path = wallpaper::cycle_wallpaper(&config, wallpaper::CycleDirection::Next)?;
        return run_apply_pipeline(&path, &config);
    }

    if cli.prev_wallpaper {
        let path = wallpaper::cycle_wallpaper(&config, wallpaper::CycleDirection::Prev)?;
        return run_apply_pipeline(&path, &config);
    }

    if cli.random {
        let wallpapers = wallpaper::scan_wallpapers(&config)?;
        if wallpapers.is_empty() {
            anyhow::bail!("No wallpapers found in {}", config.wallpaper_dir);
        }
        let current = wallpaper::current_wallpaper();
        let mut idx = rand::rng().random_range(0..wallpapers.len());
        if wallpapers.len() > 1 {
            while current.as_ref() == Some(&wallpapers[idx]) {
                idx = rand::rng().random_range(0..wallpapers.len());
            }
        }
        return run_apply_pipeline(&wallpapers[idx], &config);
    }

    if cli.reload {
        let results = reload::reload_all(config.light_mode);
        for (app, ok) in &results {
            let status = if *ok { "ok" } else { "FAIL" };
            println!("  {} ... {}", app.name(), status);
        }
        return Ok(());
    }

    // No flags — launch TUI
    app::run(config)
}

fn run_apply_pipeline(path: &Path, config: &Config) -> Result<()> {
    println!("Generating colors...");
    let generated = palette::Generated::build(path, config.light_mode)?;

    println!("Setting wallpaper: {}", path.display());
    wallpaper::set_wallpaper(path, config)?;

    for skipped in generated.write()? {
        println!("  skipped {}", skipped);
    }

    println!("Deploying templates...");
    let deployed = template::deploy_templates()?;
    for target in &deployed {
        println!("  -> {}", target);
    }

    println!("Reloading apps...");
    let results = reload::reload_all(config.light_mode);
    for (app, ok) in &results {
        let status = if *ok { "ok" } else { "FAIL" };
        println!("  {} ... {}", app.name(), status);
    }

    println!("Done.");
    Ok(())
}
