use std::future::pending;

use tokio::signal;
use tracing::{error, info};

pub async fn signal() {
    tokio::select! {
        _ = interrupt() => {},
        _ = terminate() => {},
    }

    info!("Shutdown signal received");
}

async fn interrupt() {
    if let Err(error) = signal::ctrl_c().await {
        error!(%error, "failed to listen for Ctrl+C");
        pending::<()>().await;
    }
}

#[cfg(unix)]
async fn terminate() {
    let mut stream = match signal::unix::signal(signal::unix::SignalKind::terminate()) {
        Ok(stream) => stream,
        Err(error) => {
            error!(%error, "failed to listen for SIGTERM");
            return pending::<()>().await;
        }
    };

    stream.recv().await;
}

#[cfg(not(unix))]
async fn terminate() {
    pending::<()>().await;
}
