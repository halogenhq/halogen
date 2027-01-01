// Package admin holds the orders' and the shipping desk's discussions for
// docs/panels/collaboration.md.
package admin

import (
	"halogenhq.dev/halogen/discussions"

	"shop/models"
)

// Discussions keeps the discussions of the panel's records and pages in the
// halogen_discussion_messages table. Each panel of the application takes the
// same.
var Discussions = discussions.New[models.User]("halogen_discussion_messages")

// DiscussionMutes keeps the threads that users muted and the users who get no
// email of the discussions in the halogen_discussion_mutes table.
var DiscussionMutes = discussions.NewMutes("halogen_discussion_mutes")
