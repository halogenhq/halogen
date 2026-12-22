package models

import (
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
)

// CommentStatus is where a comment is in the moderation queue.
type CommentStatus string

// The places of a comment in the moderation queue.
const (
	// CommentStatusPending is waiting for a moderator; the website doesn't
	// show it yet.
	CommentStatusPending  CommentStatus = "pending"
	CommentStatusApproved CommentStatus = "approved"
	CommentStatusSpam     CommentStatus = "spam"
)

// Label names the moderation status in the queue, in the reader's
// language.
func (s CommentStatus) Label() string {
	switch s {
	case CommentStatusPending:
		return "Pending"
	case CommentStatusApproved:
		return "Approved"
	case CommentStatusSpam:
		return "Spam"
	}

	return string(s)
}

// Color returns the color of the status's badge on a post's comments.
func (s CommentStatus) Color() schema.Color {
	switch s {
	case CommentStatusApproved:
		return schema.ColorSuccess
	case CommentStatusSpam:
		return schema.ColorDanger
	}

	return schema.ColorWarning
}

// Comment is a reader's comment on a post, written on the website and
// moderated in the panel.
type Comment struct {
	model.Model

	ID          int64  `json:"id"`
	PostID      int64  `json:"post_id"`
	AuthorName  string `json:"author_name"`
	AuthorEmail string `json:"author_email"`
	// Body is Markdown, with code blocks, as the reader wrote it.
	Body   string        `json:"body"`
	Status CommentStatus `json:"status" db:",default"`
	// IPAddress is where the website received the comment from, which
	// moderators read to spot spam.
	IPAddress *string `json:"ip_address" db:"ip_address"`
	// LockVersion counts the saves and the moderators' decisions, so that an
	// edit opened before a colleague's decision is a conflict.
	LockVersion int64     `json:"lock_version" db:",default"`
	CreatedAt   time.Time `json:"created_at"`
	UpdatedAt   time.Time `json:"updated_at"`
	// DeletedAt is when a moderator deleted the comment, which keeps it in
	// the trash until an admin deletes it for good.
	DeletedAt *time.Time `json:"deleted_at"`

	Post *Post `json:"post,omitzero" model:"belongs_to"`
}
