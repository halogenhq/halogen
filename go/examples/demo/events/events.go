// Package events holds The Forge's own events, which the website dispatches
// and the admin panel's lists follow.
package events

import "go.laravel.com/broadcast"

// CommentPosted is a reader's comment on the website, which waits for a
// moderator in the title's queue, whose list follows the title's channel,
// comments.{publication}. It carries the comment's ID alone, since every
// member of the title's staff may hear it.
type CommentPosted struct {
	// Publication is the title's slug, by which the panel's URLs and its
	// channels name it.
	Publication string `json:"-"`
	Comment     int64  `json:"comment"`
}

// BroadcastOn is the title's comments channel.
func (e CommentPosted) BroadcastOn() []broadcast.Channel {
	return []broadcast.Channel{broadcast.Private("comments." + e.Publication)}
}

// IssueReachedReaders is an issue on its way to the readers that reached
// another percent of them, which the Issues list and the issue's page show as
// it goes.
type IssueReachedReaders struct {
	// Publication is the title's slug, by which the panel's URLs and its
	// channels name it.
	Publication string `json:"-"`
	Issue       int64  `json:"issue"`
}

// BroadcastOn is the title's issues channel.
func (e IssueReachedReaders) BroadcastOn() []broadcast.Channel {
	return []broadcast.Channel{broadcast.Private("issues." + e.Publication)}
}
