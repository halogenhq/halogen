package seeders

import (
	"context"
	"time"

	"go.laravel.com/db"
)

// The job of the queued "Send" that failed on #6.
const failedSend = "019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a01"

type batchJob struct{ id, status string }

// The work that the Operations plugin shows the editors and the admins:
// yesterday morning's send of #6, whose job failed when the mail server
// refused it, the batches of that send, of #4's and of the export of the
// subscribers that is going on, and an import of a meetup's sign-up sheet
// that stopped at a row. The rows are the queue's and the workflows' tables,
// as their migrations describe them, with the job and the workflow that each
// names in this edition.
func operations(ctx context.Context) error {
	err := db.Table("failed_jobs").Insert(ctx, db.Values{
		"job_id":     failedSend,
		"connection": "database",
		"queue":      "default",
		"payload":    `{"job":"halogen.actions.queued:models.User","data":{}}`,
		"error":      "The mail server refused the connection.",
		"failed_at":  at(ctx, -1, 7, 2),
	})
	if err != nil {
		return err
	}
	sent := at(ctx, -28, 1, 3)
	for _, b := range []struct {
		id, name          string
		created, finished time.Time
		jobs              []batchJob
	}{
		{"019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a02", "Send #4", at(ctx, -28, 1, 0), sent, []batchJob{{"019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b01", "succeeded"}}},
		{"019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a03", "Send #6", at(ctx, -1, 7, 0), time.Time{}, []batchJob{{failedSend, "failed"}}},
		{"019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a04", "Export subscribers", at(ctx, -1, 23, 40), time.Time{}, []batchJob{
			{"019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b02", "succeeded"},
			{"019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b03", "succeeded"},
			{"019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b04", "pending"},
			{"019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b05", "pending"},
			{"019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b06", "pending"},
		}},
	} {
		if err := batch(ctx, b.id, b.name, b.created, b.finished, b.jobs); err != nil {
			return err
		}
	}

	return importRun(ctx)
}

func batch(ctx context.Context, id, name string, created, finished time.Time, jobs []batchJob) error {
	count := func(status string) int {
		n := 0
		for _, job := range jobs {
			if job.status == status {
				n++
			}
		}
		return n
	}
	var finishedAt *time.Time
	if !finished.IsZero() {
		finishedAt = &finished
	}
	err := db.Table("job_batches").Insert(ctx, db.Values{
		"id":           id,
		"name":         name,
		"total_jobs":   len(jobs),
		"pending_jobs": count("pending") + count("failed"),
		"failed_jobs":  count("failed"),
		"options":      "{}",
		"created_at":   created,
		"finished_at":  finishedAt,
	})
	if err != nil {
		return err
	}
	for _, job := range jobs {
		if err := db.Table("job_batch_jobs").Insert(ctx, db.Values{"batch_id": id, "job_id": job.id, "status": job.status}); err != nil {
			return err
		}
	}

	return nil
}

// The run's labels make it an import's, which only its owner resumes.
func importRun(ctx context.Context) error {
	run, failure := "019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a05", "Row 63: the address belongs to another reader."
	err := db.Table("workflow_runs").Insert(ctx, db.Values{
		"id":          run,
		"workflow":    "halogen.import:models.User",
		"input":       "{}",
		"context":     "{}",
		"connection":  "database",
		"queue":       "default",
		"status":      "failed",
		"error":       failure,
		"created_at":  at(ctx, -1, 9, 30),
		"finished_at": at(ctx, -1, 9, 32),
	})
	if err != nil {
		return err
	}
	for _, step := range []struct {
		name, status      string
		tries             int
		error             *string
		started, finished time.Time
	}{
		{"rows 1-50", "completed", 1, nil, at(ctx, -1, 9, 30), at(ctx, -1, 9, 31)},
		{"rows 51-100", "failed", 3, &failure, at(ctx, -1, 9, 31), at(ctx, -1, 9, 32)},
	} {
		err := db.Table("workflow_steps").Insert(ctx, db.Values{
			"run_id": run, "kind": "step", "name": step.name, "status": step.status, "tries": step.tries,
			"error": step.error, "started_at": step.started, "finished_at": step.finished,
		})
		if err != nil {
			return err
		}
	}
	for _, label := range [][2]string{{"import", "019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a06"}, {"rows", "120"}, {"list", "subscribers"}} {
		if err := db.Table("workflow_attributes").Insert(ctx, db.Values{"run_id": run, "name": label[0], "value": label[1]}); err != nil {
			return err
		}
	}

	return nil
}
