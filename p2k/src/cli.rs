//! The programmatic API provided by the `p2k` cli tool
mod options;

use clap::Parser as _;
use color_eyre::eyre::Result;

use crate::cli::options::Options;

pub async fn run() -> Result<()> {
    run_with_args(std::env::args()).await
}

pub async fn run_with_args(args: impl Iterator<Item = String>) -> Result<()> {
    let options = Options::parse_from(args);
    println!("Hello world! {options:#?}");
    Ok(())
}
