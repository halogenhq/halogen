package models

import (
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
)

// Category is a section of the magazine, such as News or Releases under it,
// found by its slug in URLs, as in /admin/forge/categories/news/edit.
type Category struct {
	model.Model

	ID int64 `json:"id"`
	// PublicationID is the title that the section belongs to.
	PublicationID int64  `json:"publication_id"`
	ParentID      *int64 `json:"parent_id"`
	Name          string `json:"name"`
	Slug          string `json:"slug"`
	// Color is the section's accent on the website, as hex.
	Color *string `json:"color"`
	// Icon is the section's icon in the website's menu, by its name.
	Icon *string `json:"icon"`
	// Position is the section's place in the website's menu, from 1.
	Position  int32     `json:"position" db:",default"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Publication *Publication `json:"publication,omitzero" model:"belongs_to"`
	Parent      *Category    `json:"parent,omitzero" model:"belongs_to,foreign_key=parent_id"`
	Posts       []Post       `json:"posts,omitzero" model:"has_many"`
	PostsCount  *int64       `json:"posts_count,omitzero" model:"count"`
	// Comments are the readers' comments on the section's posts, which its
	// editors moderate.
	Comments []Comment `json:"comments,omitzero" model:"has_many_through,through=posts.comments"`
}

// Swatch is the section's color in the panel, or "" for a section without
// one: that of its series in the chart of each week's posts, which takes the
// theme's chart colors by name.
func (c *Category) Swatch() schema.Color {
	if c == nil {
		return ""
	}
	switch c.Slug {
	case "news":
		return schema.ColorPrimary
	case "opinion":
		return schema.CustomColor("teal")
	case "tutorials":
		return schema.CustomColor("orange")
	}

	return ""
}

// RouteKeyName names a section in its URLs by its slug.
func (Category) RouteKeyName() string {
	return "slug"
}
