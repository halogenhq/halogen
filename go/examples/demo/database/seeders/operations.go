package seeders

import (
	"context"
	"errors"
	"fmt"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/queue"

	"demo/admin"
	"demo/models"
)

type batchJob struct{ id, status string }

// The work that the Operations plugin shows the editors and the admins: a
// reader's email of #6, which its job refused yesterday morning since #6 is
// still a draft, the batches of #4's send and of the export of the
// subscribers that is going on, an import of a meetup's sign-up sheet that
// stopped at a row, and the editor's rebuild of the search index after the
// search engine's settings changed. The batches and the runs are rows of the
// queue's, the workflows' and the plugin's tables, as their migrations
// describe them, with the workflow that the subscribers' import names in Go.
func operations(ctx context.Context) error {
	if err := refusedEmail(ctx); err != nil {
		return err
	}
	sent := at(ctx, -28, 1, 3)
	for _, b := range []struct {
		id, name          string
		created, finished time.Time
		jobs              []batchJob
	}{
		{"019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a02", "Send #4", at(ctx, -28, 1, 0), sent, []batchJob{{"019b2f6a-5e10-7c3a-9a41-6f2d0c8e1b01", "succeeded"}}},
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
	if err := rebuild(ctx); err != nil {
		return err
	}

	return importRun(ctx)
}

func rebuild(ctx context.Context) error {
	forge, err := title(ctx, "forge")
	if err != nil {
		return err
	}
	editor, err := member(ctx, "editor@example.com")
	if err != nil {
		return err
	}
	started := at(ctx, -2, 3, 10)

	return db.Table("halogen_operations_runs").Insert(ctx, db.Values{
		"run_id":      "019b2f6a-5e10-7c3a-9a41-6f2d0c8e1a07",
		"kind":        "task",
		"name":        "rebuild-search-index",
		"label":       "Rebuild the search index",
		"outcome":     "succeeded",
		"duration_ms": 48_200,
		"started_at":  started,
		"finished_at": started.Add(48 * time.Second),
		"panel":       "/admin",
		"tenant":      fmt.Sprintf("Publication:%d", forge.ID),
		"user_id":     editor.AuthIdentifier(),
	})
}

// refusedEmail fails the job of a reader's email of #6, a draft, as a worker
// does, so that its failed job keeps the payload that the queue writes, which
// a retry reads. A queue of its own on the application's database runs it,
// since the tests' queue runs each job at once and keeps no failure. It waits
// for the seed to commit, as the job's dispatch does.
func refusedEmail(ctx context.Context) error {
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		return err
	}
	draft, err := model.Query[models.Issue]().WhereEq("publication_id", forge.ID).WhereEq("number", 6).First(ctx)
	if err != nil {
		return err
	}
	reader, err := model.Query[models.Subscriber]().
		WhereEq("publication_id", forge.ID).
		WhereEq("status", models.SubscriberStatusSubscribed).
		OrderBy("id").
		First(ctx)
	if err != nil {
		return err
	}
	jobs, err := queue.New(queue.Config{
		Default:     "database",
		Connections: map[string]queue.Connection{"database": {Driver: queue.NewDatabaseDriver(nil, "jobs")}},
		Jobs:        []any{admin.SendIssueEmail{}},
		Failed:      queue.NewFailedJobs(nil, "failed_jobs"),
	})
	if err != nil {
		return err
	}
	if _, err := jobs.Dispatch(ctx, admin.SendIssueEmail{Issue: draft.ID, Reader: reader.ID}); err != nil {
		return errors.Join(err, jobs.Close())
	}

	return db.AfterCommit(ctx, func(ctx context.Context) (err error) {
		defer func() { err = errors.Join(err, jobs.Close()) }()
		worker, err := jobs.Worker("database")
		if err != nil {
			return err
		}
		reserved, err := worker.Reserve(ctx, []string{"default"})
		if err != nil || reserved == nil {
			return err
		}
		_, err = worker.Process(ctx, reserved)

		return err
	})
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
