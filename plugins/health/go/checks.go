package health

import (
	"context"
	"encoding/json/v2"
	"maps"
	"slices"
	"strconv"
	"strings"

	spatie "github.com/spatie/laravel-health-go"
	"go.laravel.com/lang"
)

// checkNames are the words of the checks that laravel-health builds in, by
// the name that its README registers each with.
var checkNames = map[string]string{
	"Backups":                   "Backups",
	"Cache":                     "Cache",
	"CpuLoad":                   "CPU load",
	"Database":                  "Database",
	"DatabaseConnectionCount":   "Database connections",
	"DatabaseSize":              "Database size",
	"DatabaseTableSize":         "Table sizes",
	"DebugMode":                 "Debug mode",
	"Environment":               "Environment",
	"FlareErrorOccurrenceCount": "Flare errors",
	"OptimizedApp":              "App optimization",
	"Queue":                     "Queue",
	"RedisMemoryUsage":          "Redis memory",
	"Schedule":                  "Schedule",
	"UsedDiskSpace":             "Disk space used",
}

// checkLabel returns the name that check shows: a built-in check's words in
// the locale of ctx, while it keeps the label that its name gives it, or else
// the label that it registered with.
func checkLabel(ctx context.Context, check spatie.Result) string {
	if name, ok := checkNames[check.Name]; ok && check.Label == check.Name {
		return lang.Get(ctx, name)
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
		return lang.Get(ctx, verdict(check.Status))
	}
	switch check.Name {
	case "DatabaseConnectionCount":
		if found, ok := measured(check); ok {
			return lang.Choice(ctx, int(found), ":count connection", ":count connections")
		}
	case "DatabaseTableSize":
		return lang.Get(ctx, verdict(check.Status))
	case "DebugMode":
		if debug, ok := metaOf[expectation[bool]](check); ok && debug.Actual != nil {
			return lang.Get(ctx, switched(*debug.Actual, "On", "Off"))
		}
	case "FlareErrorOccurrenceCount":
		if found, ok := measured(check); ok {
			return lang.Choice(ctx, int(found), ":count error", ":count errors")
		}
	case "RedisMemoryUsage":
		if memory, ok := metaOf[redisMemory](check); ok && memory.Usage != nil {
			return lang.Get(ctx, ":size MB used", "size", number(*memory.Usage))
		}
	}

	return summary
}

func verdict(status spatie.Status) string {
	switch status {
	case spatie.OK:
		return "Healthy"
	case spatie.Warning:
		return "Warning"
	case spatie.Crashed:
		return "Didn't finish"
	case spatie.Skipped:
		return "Skipped"
	default:
		return "Failing"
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
			return lang.Get(ctx, "The log has the error.")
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
var fixedMessages = map[string]map[string]string{
	"Backups": {
		"No backups found":                "No backups found.",
		"Not enough backups found":        "Not enough backups found.",
		"Too many backups found":          "Too many backups found.",
		"The youngest backup was too old": "The newest backup is too old.",
		"The oldest backup was too young": "The oldest backup is too recent.",
		"Backups are not large enough":    "No backup is large enough.",
	},
	"Cache": {
		"Could not write an application cache value.":           "Couldn't write, read and remove a cache value.",
		"Could not set or retrieve an application cache value.": "Couldn't write, read and remove a cache value.",
	},
	"Database": {"Could not connect to the database.": "Couldn't connect to the database."},
	"OptimizedApp": {
		"Configure a deployment optimization verifier for your Go application.": "Nothing verifies the deployment's optimization yet.",
	},
	"Queue":    {"Queue jobs running failed. Check meta for more information.": "The queue's jobs haven't run recently."},
	"Schedule": {"The schedule did not run yet.": "The schedule hasn't run recently."},
}

// The checks that laravel-health measures against a threshold, which keeps
// the value that it measured, with the message that says so and the name of
// its placeholder.
var thresholds = map[string]struct {
	message     string
	placeholder string
}{
	"CpuLoad":                   {"The CPU load is high (:load).", "load"},
	"DatabaseConnectionCount":   {"Too many database connections (:count).", "count"},
	"DatabaseSize":              {"The database is too large (:size GB).", "size"},
	"FlareErrorOccurrenceCount": {"Too many errors on Flare (:count).", "count"},
	"UsedDiskSpace":             {"The disk is almost full (:percentage% used).", "percentage"},
}

func builtInMessage(ctx context.Context, check spatie.Result) (string, bool) {
	message := check.NotificationMessage
	if text, ok := fixedMessages[check.Name][message]; ok {
		return lang.Get(ctx, text), true
	}
	if limit, ok := thresholds[check.Name]; ok {
		found, ok := measured(check)
		if !ok {
			return "", false
		}

		return lang.Get(ctx, limit.message, limit.placeholder, number(found)), true
	}
	switch check.Name {
	case "DatabaseTableSize":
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

		return lang.Get(ctx, "These tables are too large: :tables.", "tables", strings.Join(tables, ", ")), true
	case "DebugMode":
		debug, ok := metaOf[expectation[bool]](check)
		if !ok || debug.Actual == nil {
			return "", false
		}

		return lang.Get(ctx, switched(*debug.Actual, "Debug mode is on, and should be off.", "Debug mode is off, and should be on.")), true
	case "Environment":
		environment, ok := metaOf[expectation[string]](check)
		if !ok || environment.Actual == nil || environment.Expected == nil {
			return "", false
		}

		return lang.Get(ctx, "The environment is :actual, and should be :expected.", "actual", *environment.Actual, "expected", *environment.Expected), true
	case "RedisMemoryUsage":
		memory, ok := metaOf[redisMemory](check)
		if !ok || memory.Usage == nil {
			return "", false
		}

		return lang.Get(ctx, "Redis uses :size MB of memory.", "size", number(*memory.Usage)), true
	case "Schedule":
		if strings.HasPrefix(message, "The last run of the schedule was ") {
			return lang.Get(ctx, "The schedule hasn't run recently."), true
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

func switched(on bool, ifOn, ifOff string) string {
	if on {
		return ifOn
	}

	return ifOff
}
