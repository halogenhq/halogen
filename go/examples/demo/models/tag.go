package models

import (
	"time"

	"go.laravel.com/model"
)

// Tag is a topic that posts are tagged with, through the post_tag join table,
// curated by the editors from a post.
type Tag struct {
	model.Model

	ID int64 `json:"id"`
	// PublicationID is the title that the tag belongs to.
	PublicationID int64  `json:"publication_id"`
	Name          string `json:"name"`
	// Handle is the hashtag, lowercase and without dashes, that editors paste
	// into social posts.
	Handle    string    `json:"handle"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Publication *Publication `json:"publication,omitzero" model:"belongs_to"`
	Posts       []Post       `json:"posts,omitzero" model:"belongs_to_many"`
	PostsCount  *int64       `json:"posts_count,omitzero" model:"count"`
}

// TableName leaves tags to the meetups' topics, which are Spatie's.
func (Tag) TableName() string { return "post_tags" }
