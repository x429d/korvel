use laravel::prelude::Dates;
use laravel::queue::{Queueable, job};
use serde_json::Value;

#[derive(Queueable, Clone, Debug)]
pub struct LogRequestJob {
    pub request_data: Value,
}

#[job]
impl LogRequestJob {
    pub async fn handle(self) -> laravel::Result<()> {
        tracing::info!(
            request_data = %self.request_data,
            executed_at = %laravel::now().format("%Y-%m-%d %H:%M:%S"),
            "Job executed: LogRequestJob",
        );

        Ok(())
    }
}
