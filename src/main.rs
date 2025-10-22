use anyhow::Result;
use rmcp::service::{NotificationContext, RequestContext};
use rmcp::{ErrorData, RoleServer, Service};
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

struct WeatherService;

impl Service<RoleServer> for WeatherService {
    // TODO: We'll implement the trait methods here
}
