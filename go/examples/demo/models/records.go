package models

import (
	_ "embed"

	"halogenhq.dev/halogen/i18n"
)

var (
	//go:embed lang/records/en.json
	recordsEn []byte
	//go:embed lang/records/vi.json
	recordsVi []byte
)

// Records are the words of the magazine's records that the staff read in
// their language: the kinds, levels and languages of meetups, the headings
// that group the levels, and where readers subscribed. Its English messages are the
// catalog's fallback.
var Records = i18n.NewCatalog("records",
	"meetups.kinds.talk", "meetups.kinds.workshop", "meetups.kinds.social",
	"meetups.levels.open", "meetups.levels.beginner", "meetups.levels.intermediate", "meetups.levels.advanced", "meetups.levels.masterclass",
	"meetups.level_groups.hands_on", "meetups.level_groups.deep_dives",
	"meetups.languages.vi", "meetups.languages.en", "meetups.languages.zh", "meetups.languages.ja", "meetups.languages.ko", "meetups.languages.fr",
	"subscribers.sources.website", "subscribers.sources.panel", "subscribers.sources.import",
).Messages("en", recordsEn).Messages("vi", recordsVi)
