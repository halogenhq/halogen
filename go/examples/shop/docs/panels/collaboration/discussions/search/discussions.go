// Package admin holds the discussions whose mention picker searches emails too
// for docs/panels/collaboration.md.
package admin

import (
	"halogenhq.dev/halogen/discussions"

	"shop/models"
)

//#region panels/collaboration/mention-search

// Discussions finds a colleague to mention by name or email.
var Discussions = discussions.New[models.User]("halogen_discussion_messages").
	Search("name", "email")

	//#endregion panels/collaboration/mention-search
