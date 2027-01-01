package models

import (
	"context"
	"fmt"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
)

// Stage is where a post is in the editorial workflow, before it's published.
type Stage string

// The stages of a post.
const (
	// StagePitch is an idea the writer proposes, which an editor commissions
	// or turns down.
	StagePitch    Stage = "pitch"
	StageDraft    Stage = "draft"
	StageInReview Stage = "in_review"
	// StageReady is reviewed and ready to publish.
	StageReady Stage = "ready"
)

// Label returns the stage's name, as the panel shows it, in the reader's
// language.
func (s Stage) Label() string {
	switch s {
	case StagePitch:
		return "Pitch"
	case StageDraft:
		return "Draft"
	case StageInReview:
		return "In review"
	case StageReady:
		return "Ready"
	}

	return string(s)
}

// Color returns the color of the stage's button on the form.
func (s Stage) Color() schema.Color {
	switch s {
	case StageDraft:
		return schema.ColorInfo
	case StageInReview:
		return schema.ColorWarning
	case StageReady:
		return schema.ColorSuccess
	}

	return schema.ColorGray
}

// Icon returns the icon of the stage's button on the form.
func (s Stage) Icon() schema.Icon {
	switch s {
	case StagePitch:
		return schema.IconLightbulb
	case StageInReview:
		return schema.IconScanEye
	case StageReady:
		return schema.IconCircleCheck
	}

	return schema.IconPencilLine
}

// Visibility is who may read a published post on the website, which the
// form's radio describes.
type Visibility string

// Who may read a published post.
const (
	// VisibilityPublic is anyone on the website.
	VisibilityPublic Visibility = "public"
	// VisibilityMembers is readers who are signed in.
	VisibilityMembers Visibility = "members"
	// VisibilityPrivate is only the staff.
	VisibilityPrivate Visibility = "private"
)

// Label returns the visibility's name, as the panel shows it, in the
// reader's language.
func (v Visibility) Label() string {
	switch v {
	case VisibilityPublic:
		return "Public"
	case VisibilityMembers:
		return "Members"
	case VisibilityPrivate:
		return "Private"
	}

	return string(v)
}

// Color returns the color of the visibility's icon.
func (v Visibility) Color() schema.Color {
	switch v {
	case VisibilityPublic:
		return schema.ColorSuccess
	case VisibilityMembers:
		return schema.ColorInfo
	}

	return schema.ColorGray
}

// Icon returns the visibility's icon.
func (v Visibility) Icon() schema.Icon {
	switch v {
	case VisibilityPublic:
		return schema.IconGlobe
	case VisibilityMembers:
		return schema.IconUsers
	}

	return schema.IconLock
}

// Description returns who reads a post of the visibility, under its label.
func (v Visibility) Description() string {
	switch v {
	case VisibilityMembers:
		return "Logged-in readers"
	case VisibilityPrivate:
		return "Only the staff"
	}

	return ""
}

// Post is an article of the magazine, from pitch to publication. The slug is
// never a form field: the hooks keep it in sync with the title.
type Post struct {
	model.Model

	ID int64 `json:"id"`
	// PublicationID is the title that the post belongs to.
	PublicationID int64 `json:"publication_id"`
	// UserID is the writer.
	UserID int64 `json:"user_id"`
	// ReviewerID is the staff member who reviews the post before it's
	// published.
	ReviewerID *int64 `json:"reviewer_id"`
	CategoryID *int64 `json:"category_id"`
	// SubcategoryID is a child of the post's category.
	SubcategoryID *int64 `json:"subcategory_id"`
	// Title is the headline, which is also the page's h1.
	Title string `json:"title"`
	Slug  string `json:"slug"`
	// SEOTitle is the title search engines show, which follows the headline
	// until an editor shortens it.
	SEOTitle *string `json:"seo_title" db:"seo_title"`
	// Excerpt is the teaser under the headline, which a post needs before
	// it's ready.
	Excerpt *string `json:"excerpt"`
	// Content is the article as HTML, with its images on the private local
	// disk.
	Content *string `json:"content"`
	// Cover is the path of the cover photo on the private local disk: photos
	// are licensed, so previews are signed.
	Cover *string `json:"cover"`
	// CoverLicensed is whether the magazine holds the rights to the cover,
	// which nobody uploads without.
	CoverLicensed bool  `json:"cover_licensed" db:",default"`
	Stage         Stage `json:"stage" db:",default"`
	// SubmittedAt is when the post last entered review.
	SubmittedAt *time.Time `json:"submitted_at"`
	Published   bool       `json:"published" db:",default"`
	PublishedAt *time.Time `json:"published_at"`
	// ExpiresOn is the last day the website shows the post, such as a
	// time-limited offer's.
	ExpiresOn  *date.Date `json:"expires_on"`
	Visibility Visibility `json:"visibility" db:",default"`
	// CommentsEnabled is whether readers may comment, which the database
	// turns on for a post that leaves it out.
	CommentsEnabled *bool `json:"comments_enabled" db:",default"`
	// Featured is pinned to the top of the home page by an editor.
	Featured bool `json:"featured" db:",default"`
	// ReadingTime is in minutes.
	ReadingTime *int32 `json:"reading_time"`
	// Fee is what the magazine pays a freelance writer for the post, in VND,
	// which only admins see. Staff writers' posts carry none.
	Fee *int64 `json:"fee"`
	// CanonicalURL is where a syndicated post first ran, which only the
	// posts import sets.
	CanonicalURL *string `json:"canonical_url" db:"canonical_url"`
	// LockVersion counts the saves, so that a writer's save that an editor's
	// overtook is a conflict, even within the same second.
	LockVersion int64     `json:"lock_version" db:",default"`
	CreatedAt   time.Time `json:"created_at"`
	UpdatedAt   time.Time `json:"updated_at"`

	Publication *Publication `json:"publication,omitzero" model:"belongs_to"`
	User        *User        `json:"user,omitzero" model:"belongs_to"`
	Reviewer    *User        `json:"reviewer,omitzero" model:"belongs_to,foreign_key=reviewer_id"`
	Category    *Category    `json:"category,omitzero" model:"belongs_to"`
	Subcategory *Category    `json:"subcategory,omitzero" model:"belongs_to,foreign_key=subcategory_id"`
	Comments    []Comment    `json:"comments,omitzero" model:"has_many"`
	Tags        []Tag        `json:"tags,omitzero" model:"belongs_to_many"`
	// Issues are the newsletter's issues that lead with the post.
	Issues []Issue `json:"issues,omitzero" model:"morph_many,name=lead"`

	// CommentsCount is how many comments the post has, which the posts list
	// loads.
	CommentsCount *int64 `json:"comments_count,omitzero" model:"count"`
	// CommentsMaxCreatedAt is when its last comment was written, which the
	// View page loads.
	CommentsMaxCreatedAt *time.Time `json:"comments_max_created_at,omitzero" model:"max=comments.created_at"`
}

// LinkColumn returns the column that the post's address on the website
// follows, which the Redirects plugin watches.
func (Post) LinkColumn() string { return "slug" }

// Link returns the post's address on the website while its slug is slug, under
// its title's.
func (p Post) Link(ctx context.Context, slug string) (string, error) {
	publication, err := db.Table("publications").WhereEq("id", p.PublicationID).Value[string](ctx, "slug")

	return "/read/" + publication + "/" + slug, err
}

// Creating keeps the new post's slug to its title, dates the review that it
// is in, and lets only an editor give it a reviewer.
func (p *Post) Creating(ctx context.Context) error {
	p.Slug = Slug(p.Title)
	if p.Stage == StageInReview && p.SubmittedAt == nil {
		p.SubmittedAt = new(date.Now(ctx).UTC())
	}
	if p.ReviewerID != nil {
		return assignsReviewer(ctx)
	}

	return nil
}

// Updating keeps the post's slug to a new title, dates the review that it
// enters, and lets only an editor choose or release its reviewer.
func (p *Post) Updating(ctx context.Context, values db.Values) error {
	if title, ok := values["title"].(string); ok {
		values["slug"] = Slug(title)
	}
	enters := p.Stage != StageInReview || p.SubmittedAt == nil
	if stage, ok := values["stage"]; ok && enters && fmt.Sprint(stage) == string(StageInReview) {
		values["submitted_at"] = date.Now(ctx).UTC()
	}
	if _, ok := values["reviewer_id"]; ok {
		return assignsReviewer(ctx)
	}

	return nil
}

// The form and the Reviews manager write it alike. The seed acts as no one.
func assignsReviewer(ctx context.Context) error {
	if auth.ID(ctx) == "" {
		return nil
	}
	if !auth.User[User](ctx).Role.CanEdit() {
		return auth.Deny(lang.Get(ctx, "An editor chooses the reviewer"))
	}

	return nil
}

// PublishedRecently keeps the posts of query that readers got in the last 90
// days.
func (Post) PublishedRecently(query *model.Builder[Post]) *model.Builder[Post] {
	now := time.Now()

	return query.WhereEq("published", true).Where("published_at", ">=", now.AddDate(0, 0, -90)).Where("published_at", "<=", now)
}

// IsPublic reports whether anyone on the website may read the post at now:
// it's published, public, past its publication time and not past its last
// day.
func (p *Post) IsPublic(now time.Time) bool {
	return p.Published && p.Visibility == VisibilityPublic &&
		(p.PublishedAt == nil || !p.PublishedAt.After(now)) &&
		(p.ExpiresOn == nil || !p.ExpiresOn.Before(date.Of(now)))
}
