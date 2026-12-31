//! The server on standard input and output, beside the thread that owns the desktop.

use crate::deck::Deck;

pub fn run(monitor: Option<u32>) -> anyhow::Result<()> {
    let (jobs, desk) = std::sync::mpsc::channel();
    let deck = std::thread::Builder::new()
        .name("computer-deck".into())
        .spawn(move || match Deck::new(monitor) {
            Ok(d) => d.run(desk),
            Err(e) => tracing::error!("the desktop thread did not start: {e:#}"),
        })?;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()?;
    let served = rt.block_on(wingmode_mcp::server::Server::new(jobs).serve_stdio());
    // Reading standard input cannot be interrupted; do not wait for it.
    rt.shutdown_background();
    let _ = deck.join();
    served.map_err(anyhow::Error::msg)
}
