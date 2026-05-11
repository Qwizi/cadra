use std::process::Command;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Test,
    Bench,
    Docs,
    Coverage,
    Release { version: String },
}

const RELEASE_ORDER: &[&str] = &[
    "cadra-id",
    "cadra-core",
    "cadra-macros",
    "cadra-openapi",
    "cadra-seaorm",
    "cadra-axum",
    "cadra-cadwyn",
    "cadra",
];

fn main() -> anyhow::Result<()> {
    match Cli::parse().cmd {
        Cmd::Test => sh("cargo test --workspace --all-features"),
        Cmd::Bench => sh("cargo bench --workspace"),
        Cmd::Docs => {
            sh("mdbook build docs")?;
            sh("cargo doc --workspace --no-deps --all-features")
        }
        Cmd::Coverage => sh("cargo llvm-cov --workspace --all-features --html"),
        Cmd::Release { version } => release(&version),
    }
}

fn release(v: &str) -> anyhow::Result<()> {
    for c in RELEASE_ORDER {
        sh(&format!("cargo set-version -p {c} {v}"))?;
    }
    sh(&format!("git commit -am 'chore: release v{v}'"))?;
    sh(&format!("git tag v{v}"))?;
    for c in RELEASE_ORDER {
        sh(&format!("cargo publish -p {c}"))?;
        std::thread::sleep(std::time::Duration::from_secs(30));
    }
    Ok(())
}

fn sh(c: &str) -> anyhow::Result<()> {
    eprintln!("$ {c}");
    let s = Command::new("sh").arg("-c").arg(c).status()?;
    if !s.success() {
        anyhow::bail!("command failed: {c}");
    }
    Ok(())
}
