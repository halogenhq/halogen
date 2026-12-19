package health

import (
	"context"
	_ "embed"
	"encoding/json/v2"
	"maps"
	"slices"
	"strconv"
	"strings"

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
	textNotFinished          text = "checks.unfinished"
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

// What laravel-health's checks measure and find, in the plugin's words.
const (
	textOn                     text = "check_summaries.debug_mode.on"
	textOff                    text = "check_summaries.debug_mode.off"
	textConnections            text = "check_summaries.connections"
	textErrors                 text = "check_summaries.errors"
	textMemoryUsed             text = "check_summaries.memory"
	textNoBackups              text = "check_messages.backups.none"
	textTooFewBackups          text = "check_messages.backups.too_few"
	textTooManyBackups         text = "check_messages.backups.too_many"
	textNewestBackupTooOld     text = "check_messages.backups.too_old"
	textOldestBackupTooRecent  text = "check_messages.backups.too_recent"
	textBackupsTooSmall        text = "check_messages.backups.too_small"
	textCacheStoreUnavailable  text = "check_messages.cache.store"
	textCacheUnusable          text = "check_messages.cache.value"
	textCPULoadHigh            text = "check_messages.cpu_load"
	textDatabaseUnreachable    text = "check_messages.database"
	textTooManyConnections     text = "check_messages.database_connection_count"
	textDatabaseTooLarge       text = "check_messages.database_size"
	textTablesTooLarge         text = "check_messages.database_table_size"
	textDebugModeOn            text = "check_messages.debug_mode.on"
	textDebugModeOff           text = "check_messages.debug_mode.off"
	textWrongEnvironment       text = "check_messages.environment"
	textTooManyErrors          text = "check_messages.flare_error_occurrence_count"
	textOptimizationUnverified text = "check_messages.optimized_app"
	textQueueStalled           text = "check_messages.queue"
	textRedisMemory            text = "check_messages.redis_memory_usage"
	textScheduleStalled        text = "check_messages.schedule"
	textDiskAlmostFull         text = "check_messages.used_disk_space"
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
	textWarning, textFailed, textNoResults, textNoResultsDescription, textHealthy, textFailing, textSkipped, textNotFinished,
	textSummaryNoResults, textSummaryAllPass, textSummaryAttention, textCantView, textCantRun,
	textCheckBackups, textCheckCache, textCheckCpuLoad, textCheckDatabase, textCheckDatabaseConnectionCount, textCheckDatabaseSize,
	textCheckDatabaseTableSize, textCheckDebugMode, textCheckEnvironment, textCheckFlareErrorOccurrenceCount, textCheckOptimizedApp,
	textCheckQueue, textCheckRedisMemoryUsage, textCheckSchedule, textCheckUsedDiskSpace,
	textOn, textOff, textConnections, textErrors, textMemoryUsed, textNoBackups, textTooFewBackups, textTooManyBackups,
	textNewestBackupTooOld, textOldestBackupTooRecent, textBackupsTooSmall, textCacheStoreUnavailable, textCacheUnusable,
	textCPULoadHigh, textDatabaseUnreachable, textTooManyConnections, textDatabaseTooLarge, textTablesTooLarge,
	textDebugModeOn, textDebugModeOff, textWrongEnvironment, textTooManyErrors, textOptimizationUnverified,
	textQueueStalled, textRedisMemory, textScheduleStalled, textDiskAlmostFull,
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

// checkSummary returns the value of check's card: what the check measured,
// such as 3 ms, in the plugin's words for a check that laravel-health builds
// in, or else its status in words, as Healthy rather than the check's "ok".
func checkSummary(ctx context.Context, check spatie.Result) string {
	summary := check.ShortSummary
	// A run writes the status, as "ok", in place of a summary that a check
	// left empty, and its own words for a check that crashed.
	if summary == "" || summary == string(check.Status) || check.Status == spatie.Crashed {
		return Catalog.Message(ctx, verdict(check.Status))
	}
	switch checkNames[check.Name] {
	case textCheckDatabaseConnectionCount:
		if found, ok := measured(check); ok {
			return Catalog.MessageCount(ctx, textConnections, int(found), nil)
		}
	case textCheckDatabaseTableSize:
		return Catalog.Message(ctx, verdict(check.Status))
	case textCheckDebugMode:
		if debug, ok := metaOf[expectation[bool]](check); ok && debug.Actual != nil {
			return Catalog.Message(ctx, switched(*debug.Actual, textOn, textOff))
		}
	case textCheckFlareErrorOccurrenceCount:
		if found, ok := measured(check); ok {
			return Catalog.MessageCount(ctx, textErrors, int(found), nil)
		}
	case textCheckRedisMemoryUsage:
		if memory, ok := metaOf[redisMemory](check); ok && memory.Usage != nil {
			return Catalog.MessageWith(ctx, textMemoryUsed, map[string]string{"size": number(*memory.Usage)})
		}
	}

	return summary
}

func verdict(status spatie.Status) text {
	switch status {
	case spatie.OK:
		return textHealthy
	case spatie.Warning:
		return textWarning
	case spatie.Crashed:
		return textNotFinished
	case spatie.Skipped:
		return textSkipped
	default:
		return textFailing
	}
}

// checkMessage returns what check found, under the value of its card:
// laravel-health's message of a check that it builds in, in the plugin's
// words with the numbers that the check measured, or else the check's own
// message.
func checkMessage(ctx context.Context, check spatie.Result) string {
	if check.NotificationMessage == "" {
		if check.Status == spatie.Crashed {
			// laravel-health reports the error of a check that crashed.
			return Catalog.Message(ctx, textUnfinishedBody)
		}

		return ""
	}
	if message, ok := builtInMessage(ctx, check); ok {
		return message
	}

	return check.NotificationMessage
}

// laravel-health's messages that say the same whatever its checks measured,
// by the check that writes them.
var fixedMessages = map[text]map[string]text{
	textCheckBackups: {
		"No backups found":                textNoBackups,
		"Not enough backups found":        textTooFewBackups,
		"Too many backups found":          textTooManyBackups,
		"The youngest backup was too old": textNewestBackupTooOld,
		"The oldest backup was too young": textOldestBackupTooRecent,
		"Backups are not large enough":    textBackupsTooSmall,
	},
	textCheckCache: {
		"Could not write an application cache value.":           textCacheUnusable,
		"Could not set or retrieve an application cache value.": textCacheUnusable,
	},
	textCheckDatabase: {"Could not connect to the database.": textDatabaseUnreachable},
	textCheckOptimizedApp: {
		"Configure a deployment optimization verifier for your Go application.": textOptimizationUnverified,
	},
	textCheckQueue:    {"Queue jobs running failed. Check meta for more information.": textQueueStalled},
	textCheckSchedule: {"The schedule did not run yet.": textScheduleStalled},
}

// The checks that laravel-health measures against a threshold, which keeps
// the value that it measured, with the message that says so and the name of
// its placeholder.
var thresholds = map[text]struct {
	message     text
	placeholder string
}{
	textCheckCpuLoad:                   {textCPULoadHigh, "load"},
	textCheckDatabaseConnectionCount:   {textTooManyConnections, "count"},
	textCheckDatabaseSize:              {textDatabaseTooLarge, "size"},
	textCheckFlareErrorOccurrenceCount: {textTooManyErrors, "count"},
	textCheckUsedDiskSpace:             {textDiskAlmostFull, "percentage"},
}

func builtInMessage(ctx context.Context, check spatie.Result) (string, bool) {
	kind, message := checkNames[check.Name], check.NotificationMessage
	if key, ok := fixedMessages[kind][message]; ok {
		return Catalog.Message(ctx, key), true
	}
	if limit, ok := thresholds[kind]; ok {
		found, ok := measured(check)
		if !ok {
			return "", false
		}

		return Catalog.MessageWith(ctx, limit.message, map[string]string{limit.placeholder: number(found)}), true
	}
	switch kind {
	case textCheckDatabaseTableSize:
		sizes, ok := metaOf[map[string]tableSize](check)
		if !ok {
			return "", false
		}
		var tables []string
		for _, name := range slices.Sorted(maps.Keys(sizes)) {
			if sizes[name].Actual > sizes[name].Max {
				tables = append(tables, name)
			}
		}

		return Catalog.MessageWith(ctx, textTablesTooLarge, map[string]string{"tables": strings.Join(tables, ", ")}), true
	case textCheckDebugMode:
		debug, ok := metaOf[expectation[bool]](check)
		if !ok || debug.Actual == nil {
			return "", false
		}

		return Catalog.Message(ctx, switched(*debug.Actual, textDebugModeOn, textDebugModeOff)), true
	case textCheckEnvironment:
		environment, ok := metaOf[expectation[string]](check)
		if !ok || environment.Actual == nil || environment.Expected == nil {
			return "", false
		}

		return Catalog.MessageWith(ctx, textWrongEnvironment, map[string]string{
			"actual":   *environment.Actual,
			"expected": *environment.Expected,
		}), true
	case textCheckRedisMemoryUsage:
		memory, ok := metaOf[redisMemory](check)
		if !ok || memory.Usage == nil {
			return "", false
		}

		return Catalog.MessageWith(ctx, textRedisMemory, map[string]string{"size": number(*memory.Usage)}), true
	case textCheckSchedule:
		if strings.HasPrefix(message, "The last run of the schedule was ") {
			return Catalog.Message(ctx, textScheduleStalled), true
		}
	}

	return "", false
}

// The meta of laravel-health's checks.
type (
	measure struct {
		Value *float64 `json:"value"`
	}
	redisMemory struct {
		Usage *float64 `json:"memory_usage"`
	}
	expectation[T any] struct {
		Actual   *T `json:"actual"`
		Expected *T `json:"expected"`
	}
	tableSize struct {
		Actual float64 `json:"actualSize"`
		Max    float64 `json:"maxSize"`
	}
)

// metaOf returns the meta of check as T, whichever store kept it.
func metaOf[T any](check spatie.Result) (T, bool) {
	var meta T
	encoded, err := json.Marshal(check.Meta)
	if err != nil {
		return meta, false
	}

	return meta, json.Unmarshal(encoded, &meta) == nil
}

// measured returns the value that a check measured against a threshold.
func measured(check spatie.Result) (float64, bool) {
	found, ok := metaOf[measure](check)
	if !ok || found.Value == nil {
		return 0, false
	}

	return *found.Value, true
}

func number(value float64) string { return strconv.FormatFloat(value, 'f', -1, 64) }

func switched(on bool, ifOn, ifOff text) text {
	if on {
		return ifOn
	}

	return ifOff
}
