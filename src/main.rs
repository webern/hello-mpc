use anyhow::Result;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    match main_inner().await {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e:?}");
            ExitCode::FAILURE
        }
    }
}

async fn main_inner() -> Result<()> {
    // TODO: We'll build our weather server here
    anyhow::bail!("Not implemented!")
}
