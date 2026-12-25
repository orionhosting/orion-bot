//! Scheduled tasks.

use std::time::Duration;

use tracing::warn;

use crate::telemetry::trace;

/// Run `task` every `period`, starting one period from now.
pub fn spawn_every<F, Fut>(name: &'static str, period: Duration, task: F)
where
    F: Fn() -> Fut + Send + 'static,
    Fut: Future<Output = anyhow::Result<()>> + Send,
{
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(period);
        interval.tick().await;

        loop {
            interval.tick().await;
            let run = task();

            trace(name, async {
                if let Err(e) = run.await {
                    warn!("Scheduled task failed: {e:#}");
                }
            })
            .await;
        }
    });
}
