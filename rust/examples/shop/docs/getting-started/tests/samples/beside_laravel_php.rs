//! The samples of docs/getting-started/beside-laravel-php.md.

//#region getting-started/beside-laravel-php/batches
use laravel::config::queue::{DatabaseBatches, Queue};
use laravel::config::{self, Env};

#[config::section]
fn queue(env: &Env) -> Queue {
    let mut queue = Queue::from_env(env);
    queue.batches = DatabaseBatches::new()
        .table("panel_job_batches")
        .jobs_table("panel_job_batch_jobs");

    queue
}
//#endregion getting-started/beside-laravel-php/batches
