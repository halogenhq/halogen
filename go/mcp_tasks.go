package halogen

import (
	"fmt"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/queue"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/mcpwire"
	"halogenhq.dev/halogen/schema"
)

const (
	taskLifetime = 24 * time.Hour
	taskInterval = 5 * time.Second
)

// taskHandle is what a task's ID seals, so that it reaches no other caller.
type taskHandle struct {
	Workplace  string `json:"workplace"`
	User       string `json:"user"`
	Credential string `json:"credential"`
	Batch      string `json:"batch"`
	Action     string `json:"action"`
}

type endedRun struct {
	Action  string                 `json:"action"`
	Records []schema.RecordOutcome `json:"records"`
	Jobs    jobCounts              `json:"jobs"`
}

type jobCounts struct {
	Total     int `json:"total"`
	Processed int `json:"processed"`
	Failed    int `json:"failed"`
	Progress  int `json:"progress"`
}

func (s *mcpServer) startedTask(r *web.Request, ran ranAction) (*mcpwire.Task, error) {
	id, err := crypt.Encrypt(r, taskHandle{
		Workplace: originOf(r, s.panel, "").workplace(), User: auth.ID(r), Credential: s.caller.credential,
		Batch: ran.batch, Action: ran.label,
	})
	now := date.Now(r)

	return &mcpwire.Task{ID: id, Status: mcpwire.TaskWorking, Created: now, Updated: now, Lifetime: taskLifetime, Interval: taskInterval}, err
}

func (s *mcpServer) task(r *web.Request, id string) (taskHandle, *queue.Batch, error) {
	unknown := &mcpwire.Error{Code: mcpwire.InvalidParams, Message: "Task not found."}
	handle, err := crypt.Decrypt[taskHandle](r, id)
	if err != nil || handle.Batch == "" || handle.Workplace != originOf(r, s.panel, "").workplace() || handle.User != auth.ID(r) || handle.Credential != s.caller.credential {
		return handle, nil, unknown
	}
	batch, found, err := queue.FindBatch(r, queue.BatchID(handle.Batch))
	if err == nil && !found {
		err = unknown
	}

	return handle, batch, err
}

// Task answers the state of the queued run that the caller's task follows. One that ended reports each record's outcome.
func (s *mcpServer) Task(id string) (mcpwire.Task, error) {
	return guarded(s, func() (mcpwire.Task, error) {
		r := s.request
		handle, batch, err := s.task(r, id)
		if err != nil {
			return mcpwire.Task{}, err
		}
		run, ok, err := s.panel.findRun(r, handle.Batch)
		if err == nil && !ok {
			err = &mcpwire.Error{Code: mcpwire.InvalidParams, Message: "Task not found."}
		}
		if err != nil {
			return mcpwire.Task{}, err
		}
		task := mcpwire.Task{ID: id, Created: batch.CreatedAt, Updated: date.Now(r), Lifetime: taskLifetime, Interval: taskInterval}
		switch run.Status {
		case schema.RunStateCancelled:
			task.Status = mcpwire.TaskCancelled
		case schema.RunStateQueued:
			task.Status, task.Message = mcpwire.TaskWorking, fmt.Sprintf("%d%% of the jobs ran.", run.Progress)
		default:
			ended := endedRun{Action: handle.Action, Records: run.Records, Jobs: jobCounts{
				Total: batch.TotalJobs, Processed: batch.ProcessedJobs(), Failed: batch.FailedJobs, Progress: batch.Progress(),
			}}
			reply, err := answered("the end of the queued run of "+handle.Action, ended)
			if err != nil {
				return mcpwire.Task{}, err
			}
			task.Status, task.Result = mcpwire.TaskCompleted, new(resultOf(reply))
		}
		return task, nil
	})
}

// CancelTask cancels the jobs of the caller's task that haven't started.
func (s *mcpServer) CancelTask(id string) error {
	_, err := guarded(s, func() (struct{}, error) {
		handle, _, err := s.task(s.request, id)
		if err != nil {
			return struct{}{}, err
		}
		return struct{}{}, queue.CancelBatch(s.request, queue.BatchID(handle.Batch))
	})

	return err
}
