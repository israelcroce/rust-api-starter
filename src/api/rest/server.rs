use tokio::net::TcpListener;
use std::{env, net::SocketAddr};

use crate::api::rest::router;

pub async fn run() -> anyhow::Result<()> {
    let app = router();
    let port = env::var("PORT")
        .ok()
        .and_then(|port_str| port_str.parse::<u16>().ok())
        .unwrap_or(3000);
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(address).await?;

    log::info!("Servidor rodando em http://{}", address);

    if let Err(e) = axum::serve(listener, app.into_make_service()).await {
        log::error!("Erro ao iniciar o servidor: {}", e);
        return Err(e.into());
    }

    Ok(())
}
