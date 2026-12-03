//! Server-Sent Events (faststream) support for Rufast.

use axum::response::sse::{Event, Sse};
use futures_util::stream::Stream;
use std::convert::Infallible;
use std::time::Duration;
use tokio::time::interval;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::IntervalStream;

/// Axum handler that streams a heartbeat event every second.
pub async fn sse_handler() -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let stream = IntervalStream::new(interval(Duration::from_secs(1)))
        .map(|_| Ok(Event::default().event("heartbeat").data("rufast")));
    Sse::new(stream).keep_alive(axum::response::sse::KeepAlive::default())
}
