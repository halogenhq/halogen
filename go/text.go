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
	textBackUpNowMade            text = "back_up_now.made"
	textBackUpNowSkipped         text = "back_up_now.skipped"
	textBackUpNowFailed          text = "back_up_now.failed"
	textBackUpNowFailedBody      text = "back_up_now.failed_body"
	textDownload                 text = "download.label"
	textCantView                 text = "denied.view"
	textCantManage               text = "denied.manage"
	textCantDownload             text = "denied.download"
	textNewest                   text = "denied.newest"
	textLastRun                  text = "last_run.label"
	textLastRunFailed            text = "last_run.failed"
	textLastRunFailure           text = "last_run.failure"
	textDestination              text = "destination.label"
	textHealthy                  text = "destination.healthy"
	textUnhealthy                text = "destination.unhealthy"
	textUnreachable              text = "destination.unreachable"
	textUsage                    text = "destination.usage"
	textCantRead                 text = "problems.unreachable"
	textNoArchive                text = "problems.no_archive"
	textTooOld                   text = "problems.too_old"
	textTooLarge                 text = "problems.too_large"
	textOwnChecksFail            text = "problems.own_checks"
	textRunFailedOnDisk          text = "problems.run_failed"
	textLogged                   text = "problems.logged"
	textNoDestination            text = "destinations.empty.heading"
	textNoDestinationDescription text = "destinations.empty.description"
)

//go:embed lang/en.json
var english []byte

//go:embed lang/vi.json
var vietnamese []byte

// Catalog is what the plugin says, in English. An application gives it the
// messages of its panel's other locales with the panel's CatalogTranslations.
var Catalog = i18n.NewCatalog("backup",
	textBackups, textArchive, textArchives, textArchiveColumn, textDiskColumn, textSizeColumn, textMadeColumn,
	textMegabytes, textEmptyHeading, textEmptyDescription, textBackUpNow, textBackUpNowDescription,
	textBackUpNowMade, textBackUpNowSkipped, textBackUpNowFailed, textBackUpNowFailedBody, textDownload, textCantView,
	textCantManage, textCantDownload, textNewest, textLastRun, textLastRunFailed, textLastRunFailure, textDestination,
	textHealthy, textUnhealthy, textUnreachable, textUsage, textCantRead, textNoArchive, textTooOld, textTooLarge,
	textOwnChecksFail, textRunFailedOnDisk, textLogged, textNoDestination, textNoDestinationDescription,
).Messages("en", english).Messages("vi", vietnamese)
