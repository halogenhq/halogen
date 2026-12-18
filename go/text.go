package health

import (
	_ "embed"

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

//go:embed lang/en.json
var english []byte

//go:embed lang/vi.json
var vietnamese []byte

// Catalog is what the plugin says, which an application translates with
// halogen.Panel.CatalogTranslations, key for key of lang/en.json.
var Catalog = i18n.NewCatalog("health",
	textHealth, textRunChecks, textAllPass, textNeedAttention, textPaused, textPausedBody, textUnfinished, textUnfinishedBody,
	textFinished, textStatus, textProblems, textNoProblems, textNoRuns, textNoRunsDescription, textPassed,
	textWarning, textFailed, textNoResults, textNoResultsDescription, textHealthy, textFailing, textSkipped,
	textSummaryNoResults, textSummaryAllPass, textSummaryAttention, textCantView, textCantRun,
).Messages("en", english).Messages("vi", vietnamese)
