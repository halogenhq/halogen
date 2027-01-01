package admin

import (
	redirects "github.com/halogenhq/halogen-redirects/go"

	"demo/models"
)

// The redirects and the missing pages in the Website cluster. Both titles share the website, so either one's editors see
// them all.
func websiteRedirects() *redirects.Plugin[models.User] {
	return redirects.New[models.User]().Owner[models.Post]().MissingPages().AcrossTenants().Cluster(Website)
}
