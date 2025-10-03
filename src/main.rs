
use anyhow::Context as _;
use tokio::net::TcpListener;

mod routes;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();

    let app = routes::make().await
        .context("could not create router")?;

    #[cfg(debug_assertions)]
    let app = app.layer(tower_livereload::LiveReloadLayer::new());

    let addr = ("127.0.0.1", 3000);
    let listener = TcpListener::bind(addr).await
        .context("could not create listener")?;
    let addr = listener.local_addr()
        .context("could not get local addr of listener")?;

    tracing::info!("starting server (http://{addr})");

    axum::serve(listener, app).with_graceful_shutdown(async {
        _ = tokio::signal::ctrl_c().await;
    }).await.context("error occured whist listening")?;

    Ok(())
}


