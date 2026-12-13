package admin

import (
	"halogenhq.dev/halogen/collaboration"
	"halogenhq.dev/halogen/discussions"

	"demo/models"
)

// Discussions is the staff's discussions, kept in the
// halogen_discussion_messages table, which the application lists among its
// packages: a post's writer and editors talk it over in its review thread,
// and the editors plan each newsletter issue in its own.
var Discussions = discussions.New[models.User]("halogen_discussion_messages")

// Drafts is the collaborative drafts of the posts' articles, kept in the
// halogen_collaboration_drafts table: the writer and the editor of a post in
// review write its article together, in a draft that reaches the post only
// when one of them saves.
var Drafts = collaboration.New("halogen_collaboration_drafts")
