package redirects

import (
	_ "embed"

	"halogenhq.dev/halogen/i18n"
)

// Key is a key of the plugin's catalog.
type Key string

var (
	//go:embed resources/lang/en.json
	english []byte
	//go:embed resources/lang/vi.json
	vietnamese []byte
)

// Text is the plugin's words, in English and in Vietnamese, which Register
// adds to the panel. In a locale that it doesn't ship, they read in English.
var Text = i18n.NewCatalog[Key]("redirects",
	"redirects.model", "redirects.plural", "redirects.navigation", "redirects.old_link",
	"redirects.leads_to", "redirects.status", "redirects.status_help", "redirects.old_link_placeholder",
	"redirects.leads_to_placeholder", "redirects.status_301", "redirects.status_308", "redirects.status_302", "redirects.kept",
	"redirects.post", "redirects.added_by_an_editor", "redirects.kept_by_editors", "redirects.old_link_taken", "check.title", "check.link", "check.link_help",
	"check.answer", "check.answer_placeholder", "check.post_links", "check.old_links_kept",
	"check.submit", "check.leads_to", "check.served",
	"notice.kept", "notice.old_links_lead", "broken.lead", "broken.download",
).Messages("en", english).Messages("vi", vietnamese)
