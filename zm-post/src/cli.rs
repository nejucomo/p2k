use color_eyre::eyre::Result;

pub async fn run() -> Result<()> {
    run_with_args(std::env::args()).await
}

pub async fn run_with_args(args: impl Iterator<Item = String>) -> Result<()> {
    println!("Hello world! {:?}", args.collect::<Vec<_>>());
    Ok(())
}
