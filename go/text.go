package health

import (
	"context"
	_ "embed"

	spatie "github.com/spatie/laravel-health-go"

	"halogenhq.dev/halogen/i18n"
)

// text is a key of what the plugin says, in lang/en.json, which the crate's
// catalog matches key for key.
type text string

const (
	textHealth               text = "health"
	textRunChecks            text = "run_checks.label"
	textAllPass              text = "run_checks.passed"
	textNeedAttention        text = "run_checks.attention"
	textPaused               text = "run_checks.paused"
	textPausedBody           text = "run_checks.paused_body"
	textUnfinished           text = "run_checks.failed"
	textUnfinishedBody       text = "run_checks.failed_body"
	textFinished             text = "runs.finished"
	textStatus               text = "runs.status"
	textProblems             text = "runs.problems"
	textNoProblems           text = "runs.no_problems"
	textRuns                 text = "runs.heading"
	textNoRuns               text = "runs.empty.heading"
	textNoRunsDescription    text = "runs.empty.description"
	textPassed               text = "status.passed"
	textWarning              text = "status.warning"
	textFailed               text = "status.failed"
	textNoResults            text = "checks.empty.heading"
	textNoResultsDescription text = "checks.empty.description"
	textHealthy              text = "checks.healthy"
	textFailing              text = "checks.failing"
	textSkipped              text = "checks.skipped"
	textSummaryNoResults     text = "summary.no_results"
	textSummaryAllPass       text = "summary.all_pass"
	textSummaryAttention     text = "summary.attention"
	textCantView             text = "denied.view"
	textCantRun              text = "denied.run"
)

// The words of the checks that laravel-health builds in.
const (
	textCheckBackups                   text = "check_names.backups"
	textCheckCache                     text = "check_names.cache"
	textCheckCpuLoad                   text = "check_names.cpu_load"
	textCheckDatabase                  text = "check_names.database"
	textCheckDatabaseConnectionCount   text = "check_names.database_connection_count"
	textCheckDatabaseSize              text = "check_names.database_size"
	textCheckDatabaseTableSize         text = "check_names.database_table_size"
	textCheckDebugMode                 text = "check_names.debug_mode"
	textCheckEnvironment               text = "check_names.environment"
	textCheckFlareErrorOccurrenceCount text = "check_names.flare_error_occurrence_count"
	textCheckOptimizedApp              text = "check_names.optimized_app"
	textCheckQueue                     text = "check_names.queue"
	textCheckRedisMemoryUsage          text = "check_names.redis_memory_usage"
	textCheckSchedule                  text = "check_names.schedule"
	textCheckUsedDiskSpace             text = "check_names.used_disk_space"
)

//go:embed lang/en.json
var english []byte

//go:embed lang/vi.json
var vietnamese []byte

// Catalog is what the plugin says, which an application translates with
// halogen.Panel.CatalogTranslations, key for key of lang/en.json.
var Catalog = i18n.NewCatalog("health",
	textHealth, textRunChecks, textAllPass, textNeedAttention, textPaused, textPausedBody, textUnfinished, textUnfinishedBody,
	textFinished, textStatus, textProblems, textNoProblems, textRuns, textNoRuns, textNoRunsDescription, textPassed,
	textWarning, textFailed, textNoResults, textNoResultsDescription, textHealthy, textFailing, textSkipped,
	textSummaryNoResults, textSummaryAllPass, textSummaryAttention, textCantView, textCantRun,
	textCheckBackups, textCheckCache, textCheckCpuLoad, textCheckDatabase, textCheckDatabaseConnectionCount, textCheckDatabaseSize,
	textCheckDatabaseTableSize, textCheckDebugMode, textCheckEnvironment, textCheckFlareErrorOccurrenceCount, textCheckOptimizedApp,
	textCheckQueue, textCheckRedisMemoryUsage, textCheckSchedule, textCheckUsedDiskSpace,
).Messages("en", english).Messages("vi", vietnamese)

// checkNames are the words of the checks that laravel-health builds in, by
// the name that its README registers each with.
var checkNames = map[string]text{
	"Backups":                   textCheckBackups,
	"Cache":                     textCheckCache,
	"CpuLoad":                   textCheckCpuLoad,
	"Database":                  textCheckDatabase,
	"DatabaseConnectionCount":   textCheckDatabaseConnectionCount,
	"DatabaseSize":              textCheckDatabaseSize,
	"DatabaseTableSize":         textCheckDatabaseTableSize,
	"DebugMode":                 textCheckDebugMode,
	"Environment":               textCheckEnvironment,
	"FlareErrorOccurrenceCount": textCheckFlareErrorOccurrenceCount,
	"OptimizedApp":              textCheckOptimizedApp,
	"Queue":                     textCheckQueue,
	"RedisMemoryUsage":          textCheckRedisMemoryUsage,
	"Schedule":                  textCheckSchedule,
	"UsedDiskSpace":             textCheckUsedDiskSpace,
}

// checkLabel returns the name that check shows: a built-in check's words in
// the locale of ctx, while it keeps the label that its name gives it, or else
// the label that it registered with.
func checkLabel(ctx context.Context, check spatie.Result) string {
	if key, ok := checkNames[check.Name]; ok && check.Label == check.Name {
		return Catalog.Message(ctx, key)
	}

	return check.Label
}
