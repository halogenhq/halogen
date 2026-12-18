package operations

import (
	"context"
	_ "embed"

	"halogenhq.dev/halogen/i18n"
)

// text is a key of what the plugin says, in lang/en.json, which the crate's
// catalog matches key for key where both editions say the same.
type text string

const (
	textOperations                  text = "operations"
	textDeniedView                  text = "denied.view"
	textDeniedManage                text = "denied.manage"
	textActionsCancel               text = "actions.cancel"
	textActionsRetry                text = "actions.retry"
	textPlaceholdersNotYet          text = "placeholders.not_yet"
	textPlaceholdersNone            text = "placeholders.none"
	textUnitsPercent                text = "units.percent"
	textQueuesTitle                 text = "queues.title"
	textQueuesLabel                 text = "queues.label"
	textQueuesSizes                 text = "queues.sizes"
	textQueuesEstimated             text = "queues.estimated"
	textQueuesOldest                text = "queues.oldest"
	textQueuesNotCounted            text = "queues.not_counted"
	textQueuesNotCountedDescription text = "queues.not_counted.description"
	textQueuesNoAnswer              text = "queues.no_answer"
	textQueuesNoAnswerDescription   text = "queues.no_answer.description"
	textQueuesEmptyHeading          text = "queues.empty.heading"
	textQueuesEmptyDescription      text = "queues.empty.description"
	textFailedJobsModel             text = "failed_jobs.model"
	textFailedJobsModels            text = "failed_jobs.models"
	textFailedJobsNavigation        text = "failed_jobs.navigation"
	textFailedJobsJob               text = "failed_jobs.job"
	textFailedJobsUnknown           text = "failed_jobs.unknown"
	textFailedJobsQueue             text = "failed_jobs.queue"
	textFailedJobsConnection        text = "failed_jobs.connection"
	textFailedJobsFailedAt          text = "failed_jobs.failed_at"
	textFailedJobsError             text = "failed_jobs.error"
	textFailedJobsSearch            text = "failed_jobs.search"
	textFailedJobsEmptyHeading      text = "failed_jobs.empty.heading"
	textFailedJobsEmptyDescription  text = "failed_jobs.empty.description"
	textFailedJobsRetryDescription  text = "failed_jobs.retry.description"
	textFailedJobsRetrySelection    text = "failed_jobs.retry.selection"
	textFailedJobsRetryDone         text = "failed_jobs.retry.done"
	textFailedJobsRetryGone         text = "failed_jobs.retry.gone"
	textFailedJobsRetryRefused      text = "failed_jobs.retry.refused"
	textFailedJobsRetrySkipped      text = "failed_jobs.retry.skipped"
	textFailedJobsRetryFailed       text = "failed_jobs.retry.failed"
	textBatchesModel                text = "batches.model"
	textBatchesModels               text = "batches.models"
	textBatchesNavigation           text = "batches.navigation"
	textBatchesName                 text = "batches.name"
	textBatchesUnnamed              text = "batches.unnamed"
	textBatchesState                text = "batches.state"
	textBatchesProgress             text = "batches.progress"
	textBatchesJobs                 text = "batches.jobs"
	textBatchesFailed               text = "batches.failed"
	textBatchesDispatched           text = "batches.dispatched"
	textBatchesFinishedAt           text = "batches.finished_at"
	textBatchesRunning              text = "batches.running"
	textBatchesFinished             text = "batches.finished"
	textBatchesFailing              text = "batches.failing"
	textBatchesCancelled            text = "batches.cancelled"
	textBatchesEmptyHeading         text = "batches.empty.heading"
	textBatchesCancelDescription    text = "batches.cancel.description"
	textBatchesCancelDone           text = "batches.cancel.done"
	textBatchesRetryLabel           text = "batches.retry.label"
	textBatchesRetryDescription     text = "batches.retry.description"
	textBatchesRetryDone            text = "batches.retry.done"
	textBatchesRetryRefused         text = "batches.retry.refused"
	textBatchesRetryNone            text = "batches.retry.none"
	textRunsModel                   text = "runs.model"
	textRunsModels                  text = "runs.models"
	textRunsNavigation              text = "runs.navigation"
	textRunsDescription             text = "runs.description"
	textRunsWorkflow                text = "runs.workflow"
	textRunsStatus                  text = "runs.status"
	textRunsStarted                 text = "runs.started"
	textRunsEnded                   text = "runs.ended"
	textRunsWakes                   text = "runs.wakes"
	textRunsNothingScheduled        text = "runs.nothing_scheduled"
	textRunsAttributes              text = "runs.attributes"
	textRunsError                   text = "runs.error"
	textRunsNoError                 text = "runs.no_error"
	textRunsSteps                   text = "runs.steps"
	textRunsStep                    text = "runs.step"
	textRunsTries                   text = "runs.tries"
	textRunsPending                 text = "runs.pending"
	textRunsRunning                 text = "runs.running"
	textRunsWaiting                 text = "runs.waiting"
	textRunsCompleted               text = "runs.completed"
	textRunsFailed                  text = "runs.failed"
	textRunsCancelled               text = "runs.cancelled"
	textRunsEmptyHeading            text = "runs.empty.heading"
	textRunsImportHeading           text = "runs.import.heading"
	textRunsImportDescription       text = "runs.import.description"
	textRunsRetryDescription        text = "runs.retry.description"
	textRunsRetryDone               text = "runs.retry.done"
	textRunsRetryRefused            text = "runs.retry.refused"
	textRunsCancelDescription       text = "runs.cancel.description"
	textRunsCancelDone              text = "runs.cancel.done"
	textRunsCancelRefused           text = "runs.cancel.refused"
	textScheduleTitle               text = "schedule.title"
	textScheduleTask                text = "schedule.task"
	textScheduleHealth              text = "schedule.health"
	textScheduleRuns                text = "schedule.runs"
	textScheduleLastFinished        text = "schedule.last_finished"
	textScheduleNever               text = "schedule.never"
	textScheduleNextDue             text = "schedule.next_due"
	textScheduleSync                text = "schedule.sync"
	textScheduleHealthy             text = "schedule.healthy"
	textScheduleRunning             text = "schedule.running"
	textScheduleFailed              text = "schedule.failed"
	textScheduleLate                text = "schedule.late"
	textScheduleNotSynced           text = "schedule.not_synced"
	textScheduleEmptyHeading        text = "schedule.empty.heading"
	textScheduleEmptyDescription    text = "schedule.empty.description"
)

//go:embed lang/en.json
var english []byte

//go:embed lang/vi.json
var vietnamese []byte

// Catalog is what the plugin says, in English. An application gives it the
// messages of its panel's other locales with the panel's CatalogTranslations.
var Catalog = i18n.NewCatalog("operations",
	textOperations, textDeniedView, textDeniedManage, textActionsCancel, textActionsRetry, textPlaceholdersNotYet,
	textPlaceholdersNone, textUnitsPercent, textQueuesTitle, textQueuesLabel, textQueuesSizes, textQueuesEstimated,
	textQueuesOldest, textQueuesNotCounted, textQueuesNotCountedDescription, textQueuesNoAnswer,
	textQueuesNoAnswerDescription,
	textQueuesEmptyHeading, textQueuesEmptyDescription, textFailedJobsModel, textFailedJobsModels,
	textFailedJobsNavigation, textFailedJobsJob, textFailedJobsUnknown, textFailedJobsQueue, textFailedJobsConnection,
	textFailedJobsFailedAt, textFailedJobsError, textFailedJobsSearch, textFailedJobsEmptyHeading,
	textFailedJobsEmptyDescription, textFailedJobsRetryDescription, textFailedJobsRetrySelection,
	textFailedJobsRetryDone, textFailedJobsRetryGone, textFailedJobsRetryRefused, textFailedJobsRetrySkipped,
	textFailedJobsRetryFailed, textBatchesModel, textBatchesModels, textBatchesNavigation, textBatchesName,
	textBatchesUnnamed, textBatchesState, textBatchesProgress, textBatchesJobs, textBatchesFailed,
	textBatchesDispatched, textBatchesFinishedAt, textBatchesRunning, textBatchesFinished, textBatchesFailing,
	textBatchesCancelled, textBatchesEmptyHeading, textBatchesCancelDescription, textBatchesCancelDone,
	textBatchesRetryLabel, textBatchesRetryDescription, textBatchesRetryDone, textBatchesRetryRefused,
	textBatchesRetryNone, textRunsModel, textRunsModels, textRunsNavigation, textRunsDescription, textRunsWorkflow,
	textRunsStatus, textRunsStarted, textRunsEnded, textRunsWakes, textRunsNothingScheduled, textRunsAttributes,
	textRunsError, textRunsNoError, textRunsSteps, textRunsStep, textRunsTries, textRunsPending, textRunsRunning,
	textRunsWaiting, textRunsCompleted, textRunsFailed, textRunsCancelled, textRunsEmptyHeading,
	textRunsImportHeading, textRunsImportDescription, textRunsRetryDescription, textRunsRetryDone,
	textRunsRetryRefused, textRunsCancelDescription, textRunsCancelDone, textRunsCancelRefused, textScheduleTitle,
	textScheduleTask, textScheduleHealth, textScheduleRuns, textScheduleLastFinished, textScheduleNever,
	textScheduleNextDue, textScheduleSync, textScheduleHealthy, textScheduleRunning, textScheduleFailed,
	textScheduleLate, textScheduleNotSynced, textScheduleEmptyHeading, textScheduleEmptyDescription,
).Messages("en", english).Messages("vi", vietnamese)

// The words of a value that a table or an entry labels when it's built, with
// no request to read the locale of, until Halogen takes a catalog's label for
// a value.
func word(key text) string { return Catalog.Message(context.Background(), key) }
