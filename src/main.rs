mod api;

use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    setup()?;

    log::info!("Inicializando app...");

    api::rest::server::run().await?;

    Ok(())
}

fn setup() -> anyhow::Result<()> {
    env_logger::init();
    print_env();

    Ok(())
}

fn print_env() {
    log::info!("Variáveis de ambiente:");

    for (key, value) in env::vars() {
        log::info!("{}: {}", key, value)
    }
}
