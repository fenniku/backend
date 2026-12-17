use std::error::Error;

use tokio::net::TcpListener;
use tracing::info;

mod routes;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    fenniku_core::tracing::init();

    let settings = fenniku_config::load()?;
    let _database = fenniku_database::Database::connect(&settings.database).await?;

    let listener = TcpListener::bind(&settings.services.juniper.address).await?;

    info!(
        address = %listener.local_addr()?,
        "Juniper server started"
    );

    axum::serve(listener, routes::router())
        .with_graceful_shutdown(fenniku_core::shutdown::signal())
        .await?;

    Ok(())
}
