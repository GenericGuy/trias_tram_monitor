mod handlers;
mod responses;
mod trias;

use crate::{
    handlers::{AppConfig, AppState},
    trias::{client::TriasAPI, stop_point::StopPoint},
};
use anyhow::Result;
use axum::{Router, routing::get};
use clap::{Parser, value_parser};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
    sync::watch,
    time::{MissedTickBehavior, interval},
};

#[derive(Parser, Debug)]
#[command(about)]
struct Args {
    /// URL for the TRIAS API
    #[arg(short, long, value_name = "URL")]
    trias_api: String,

    /// Search for a stop point by name
    #[arg(short, long, value_name = "STOP NAME", conflicts_with_all = ["stop_point_ref", "include_list", "fetch_count", "num_departures", "refresh_secs", "port"])]
    query: Option<String>,

    /// Stop point reference (required for serving)
    #[arg(short, long, required_unless_present = "query")]
    stop_point_ref: Option<String>,

    /// Filter for specific lines, separated by comma, e.g. "1,IC 532 InterCity" to only show lines "1" and "IC 532 InterCity"
    #[arg(short, long, num_args = 0.., value_delimiter = ',')]
    include_list: Vec<String>,

    /// Number of departures to fetch (filtering is applied afterwards)
    #[arg(short, long, default_value_t = 30)]
    fetch_count: usize,

    /// Number of departures to show
    #[arg(short, long, default_value_t = 3)]
    num_departures: usize,

    /// Refresh interval
    #[arg(short, long, default_value_t = 10, value_parser = value_parser!(u64).range(5..60))]
    refresh_secs: u64,

    /// Port to listen on
    #[arg(short, long, default_value_t = 3000)]
    port: u16,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    if let Some(query) = args.query {
        println!("Searching for stop '{}'...", query);

        let client = TriasAPI::new(&args.trias_api, args.refresh_secs - 1);
        let xml = client.fetch_stop_points(&query).await?;

        let stop_points = StopPoint::parse(&xml)?;

        println!("\nResults:");
        for stop_point in stop_points {
            println!("- {}", stop_point);
        }
    } else {
        let (response_tx, response_rx) = watch::channel(None);

        let state = AppState {
            config: Arc::new(AppConfig {
                trias_client: TriasAPI::new(&args.trias_api, args.refresh_secs - 1),
                stop_point_ref: args.stop_point_ref.expect("Guaranteed by clap"),
                num_departures: args.num_departures,
                include_list: args.include_list,
                fetch_count: args.fetch_count,
            }),
            response_tx: response_tx,
            response_rx: response_rx,
        };

        // Setup background refresh task
        let state_copy = state.clone();
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(args.refresh_secs));
            ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

            loop {
                ticker.tick().await;
                let start = std::time::Instant::now();

                match handlers::fetch_and_update(&state_copy).await {
                    Ok(_) => println!(
                        "[{:?}] Refreshed (took {:.2} sec)",
                        chrono::Local::now(),
                        start.elapsed().as_secs_f32()
                    ),
                    Err(e) => eprintln!(
                        "[{:?}] Refresh failed after {:.2} sec: {}",
                        chrono::Local::now(),
                        start.elapsed().as_secs_f32(),
                        e
                    ),
                }
            }
        });

        let app = Router::new()
            .route("/", get(handlers::index_handler))
            .route("/sse/departures", get(handlers::sse_departures_handler))
            .route("/style.css", get(handlers::style_handler))
            .route("/app.js", get(handlers::js_handler))
            .with_state(state);

        let addr = SocketAddr::from(([0, 0, 0, 0], args.port));
        let listener = tokio::net::TcpListener::bind(addr).await?;

        println!("Listening on http://{}", addr);
        axum::serve(listener, app.into_make_service()).await?;
    }

    Ok(())
}
