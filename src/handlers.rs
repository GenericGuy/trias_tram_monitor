use anyhow::Result;
use axum::{
    extract::State,
    http::header,
    response::{
        IntoResponse,
        sse::{Event, KeepAlive, Sse},
    },
};
use futures::stream::Stream;
use std::sync::Arc;
use tokio::sync::watch;
use tokio_stream::{StreamExt, wrappers::WatchStream};

use crate::{
    responses::ApiResponse,
    trias::{client::TriasAPI, departure::DepartureData},
};

pub struct AppConfig {
    pub trias_client: TriasAPI,
    pub stop_point_ref: String,
    pub include_list: Vec<String>,
    pub num_departures: usize,
    pub fetch_count: usize,
}

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub response_tx: watch::Sender<Option<String>>,
    pub response_rx: watch::Receiver<Option<String>>,
}

pub async fn fetch_and_update(state: &AppState) -> Result<()> {
    let xml = state
        .config
        .trias_client
        .fetch_departures(&state.config.stop_point_ref, state.config.fetch_count)
        .await?;

    let deps = DepartureData::parse(&xml)?;
    let resp = ApiResponse::new(
        &deps,
        state.config.num_departures,
        &state.config.include_list,
    );

    state
        .response_tx
        .send_replace(Some(serde_json::to_string(&resp)?));

    Ok(())
}

pub async fn sse_departures_handler(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, std::convert::Infallible>>> {
    let stream = WatchStream::new(state.response_rx.clone())
        .filter_map(|json| json)
        .map(|json| Ok(Event::default().data(json)));

    Sse::new(stream).keep_alive(KeepAlive::default())
}

pub async fn index_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/html")],
        include_str!("../static/index.html"),
    )
}

pub async fn style_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css")],
        include_str!("../static/style.css"),
    )
}

pub async fn js_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/javascript")],
        include_str!("../static/app.js"),
    )
}
