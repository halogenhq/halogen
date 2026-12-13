// Package admin holds the orders' and the shipping desk's discussions, of
// the Go edition's page "Discuss records and pages"
// (docs/go/realtime/discussions.md).
package admin

import (
	"halogenhq.dev/halogen/discussions"

	"shop/models"
)

// Discussions keeps the discussions of the panel's records and pages in the
// halogen_discussion_messages table. List it in Packages in bootstrap/app.go,
// before the panel.
var Discussions = discussions.New[models.User]("halogen_discussion_messages")
