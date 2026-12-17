package backup

import (
	_ "embed"

	"halogenhq.dev/halogen/i18n"
)

// text is a key of what the plugin says, in lang/en.json, which the crate's
// catalog matches key for key.
type text string

const (
	textBackups                  text = "backups"
	textArchive                  text = "archive"
	textArchives                 text = "archives"
	textArchiveColumn            text = "columns.archive"
	textDiskColumn               text = "columns.disk"
	textSizeColumn               text = "columns.size"
	textMadeColumn               text = "columns.made"
	textMegabytes                text = "units.megabytes"
	textEmptyHeading             text = "empty.heading"
	textEmptyDescription         text = "empty.description"
	textBackUpNow                text = "back_up_now.label"
	textBackUpNowDescription     text = "back_up_now.description"
	textBackUpNowQueued          text = "back_up_now.queued"
	textBackUpNowBusy            text = "back_up_now.busy"
	textDownload                 text = "download.label"
	textCantView                 text = "denied.view"
	textCantManage               text = "denied.manage"
	textCantDownload             text = "denied.download"
	textNewest                   text = "denied.newest"
	textRunWaiting               text = "run.waiting"
	textRunRunning               text = "run.running"
	textRunFinished              text = "run.finished"
	textRunSkipped               text = "run.skipped"
	textRunFailed                text = "run.failed"
	textRunStartedBy             text = "run.started_by"
	textRunFailedFor             text = "run.failed_for"
	textScheduledRun             text = "scheduled.label"
	textScheduledFailure         text = "scheduled.failure"
	textDestination              text = "destination.label"
	textHealthy                  text = "destination.healthy"
	textUnhealthy                text = "destination.unhealthy"
	textUnreachable              text = "destination.unreachable"
	textUsage                    text = "destination.usage"
	textCantRead                 text = "problems.unreachable"
	textNoArchive                text = "problems.no_archive"
	textTooOld                   text = "problems.too_old"
	textTooLarge                 text = "problems.too_large"
	textRunFailedOnDisk          text = "problems.run_failed"
	textNoDestination            text = "destinations.empty.heading"
	textNoDestinationDescription text = "destinations.empty.description"
)

//go:embed lang/en.json
var english []byte

// Catalog is what the plugin says, in English. An application gives it the
// messages of its panel's other locales with the panel's CatalogTranslations.
var Catalog = i18n.NewCatalog("backup",
	textBackups, textArchive, textArchives, textArchiveColumn, textDiskColumn, textSizeColumn, textMadeColumn,
	textMegabytes, textEmptyHeading, textEmptyDescription, textBackUpNow, textBackUpNowDescription,
	textBackUpNowQueued, textBackUpNowBusy, textDownload, textCantView, textCantManage, textCantDownload, textNewest,
	textRunWaiting, textRunRunning, textRunFinished, textRunSkipped, textRunFailed, textRunStartedBy,
	textRunFailedFor, textScheduledRun, textScheduledFailure, textDestination, textHealthy, textUnhealthy,
	textUnreachable, textUsage, textCantRead,
	textNoArchive, textTooOld, textTooLarge, textRunFailedOnDisk, textNoDestination, textNoDestinationDescription,
).Messages("en", english)
