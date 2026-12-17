use std::error::Error;

use tokio::net::TcpListener;
use tracing::info;

use fenniku_core::state::AppStateBuilder;

mod routes;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    fenniku_core::tracing::init();

    let state = AppStateBuilder::new().build().await?;

    let listener = TcpListener::bind(&state.settings.services.juniper.address).await?;

    info!(
        address = %listener.local_addr()?,
        "Juniper server started"
    );

    axum::serve(listener, routes::router(state))
        .with_graceful_shutdown(fenniku_core::shutdown::signal())
        .await?;

    Ok(())
}
