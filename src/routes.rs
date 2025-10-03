use axum::{routing::get, Router};
use maud::{html, Markup};

mod layout;
use layout::*;

pub async fn make() -> anyhow::Result<Router> {
    let router = Router::new()
        .route("/", get(index));

    Ok(router)
}


async fn index() -> Markup {
    layout_raw("index", html! {
        "hi"
    })
}

