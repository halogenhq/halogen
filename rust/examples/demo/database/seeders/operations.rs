use laravel::db::{self, values};
use laravel::time::Timestamp;

use super::at;

// The job of the queued "Send" that failed on #6.
const FAILED_SEND: &str = "019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a01";

/// The work that the Operations plugin shows the editors and the admins: yesterday morning's send of #6, whose job
/// failed when the mail server refused it, the batches of that send, of #4's and of the export of the subscribers that
/// is going on, and an import of a meetup's sign-up sheet that stopped at a row. The rows are the queue's and the
/// workflows' tables, as their migrations describe them, with the job and the workflow that each names in this edition.
pub async fn operations() -> laravel::Result<()> {
    db::table("failed_jobs")
        .insert(values! {
            job_id: FAILED_SEND,
            connection: "database",
            queue: "default",
            payload: r#"{"job":"app::admin::resources::issues::IssueResourceQueuedRun","data":{}}"#,
            error: "The mail server refused the connection.",
            failed_at: at(-1, 7, 2)?,
        })
        .await?;

    for (id, name, created, finished, jobs) in [
        (
            "019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a02",
            "Send #4",
            at(-28, 1, 0)?,
            Some(at(-28, 1, 3)?),
            &[("019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b01", "succeeded")][..],
        ),
        (
            "019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a03",
            "Send #6",
            at(-1, 7, 0)?,
            None,
            &[(FAILED_SEND, "failed")][..],
        ),
        (
            "019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a04",
            "Export subscribers",
            at(-1, 23, 40)?,
            None,
            &[
                ("019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b02", "succeeded"),
                ("019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b03", "succeeded"),
                ("019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b04", "pending"),
                ("019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b05", "pending"),
                ("019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b06", "pending"),
            ][..],
        ),
    ] {
        batch(id, name, created, finished, jobs).await?;
    }

    import_run().await
}

async fn batch(
    id: &str,
    name: &str,
    created: Timestamp,
    finished: Option<Timestamp>,
    jobs: &[(&str, &str)],
) -> laravel::Result<()> {
    let count = |status: &str| jobs.iter().filter(|(_, job)| *job == status).count();
    db::table("job_batches")
        .insert(values! {
            id: id,
            name: name,
            total_jobs: jobs.len() as i64,
            pending_jobs: (count("pending") + count("failed")) as i64,
            failed_jobs: count("failed") as i64,
            options: "{}",
            created_at: created,
            finished_at: finished,
        })
        .await?;
    for (job, status) in jobs {
        db::table("job_batch_jobs")
            .insert(values! { batch_id: id, job_id: *job, status: *status })
            .await?;
    }
    Ok(())
}

// The run's labels make it an import's, which only its owner resumes.
async fn import_run() -> laravel::Result<()> {
    let run = "019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a05";
    let error = "Row 63: the address belongs to another reader.";
    db::table("workflow_runs")
        .insert(values! {
            id: run,
            workflow: "app::admin::resources::subscribers::SubscriberResourceImport",
            input: "{}",
            context: "{}",
            connection: "database",
            queue: "default",
            status: "failed",
            error: error,
            created_at: at(-1, 9, 30)?,
            finished_at: Some(at(-1, 9, 32)?),
        })
        .await?;
    for (name, status, tries, failure, started, finished) in [
        ("rows 1-50", "completed", 1, None, at(-1, 9, 30)?, at(-1, 9, 31)?),
        ("rows 51-100", "failed", 3, Some(error), at(-1, 9, 31)?, at(-1, 9, 32)?),
    ] {
        db::table("workflow_steps")
            .insert(values! {
                run_id: run,
                kind: "step",
                name: name,
                status: status,
                tries: tries,
                error: failure,
                started_at: started,
                finished_at: Some(finished),
            })
            .await?;
    }
    for (name, value) in [
        ("import", "019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a06"),
        ("rows", "120"),
        ("list", "subscribers"),
    ] {
        db::table("workflow_attributes")
            .insert(values! { run_id: run, name: name, value: value })
            .await?;
    }
    Ok(())
}
