package form_test

import (
	"context"
	"fmt"
	"strconv"
	"time"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type Post struct {
	ID      int64   `json:"id"`
	Title   string  `json:"title"`
	Summary *string `json:"summary"`
	Status  Status  `json:"status"`
	// The path of the image that the cover's field stores.
	Cover       *string    `json:"cover"`
	Views       int64      `json:"views"`
	Featured    bool       `json:"featured" db:",default"`
	PublishedAt *time.Time `json:"published_at"`
}

type Status string

const (
	StatusDraft     Status = "draft"
	StatusPublished Status = "published"
)

func (s Status) Label() string {
	if s == StatusPublished {
		return "Published"
	}

	return "Draft"
}

type User struct {
	ID      int64 `json:"id"`
	IsStaff bool  `json:"is_staff"`
}

func (u User) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (User) AuthPassword() string      { return "" }
func (User) AuthRememberToken() string { return "" }

func Staff() auth.Ability[User] {
	return func(_ context.Context, user *User) error { return auth.Allow(user.IsStaff) }
}

func StaffOnPost(*Post) auth.Ability[User] { return Staff() }

// Panel returns the blog's panel, whose posts build writes the form of.
func Panel(build func(p *Post) *form.Form) *halogen.Panel[User] {
	posts := halogen.For[User]().NewResource[Post]().
		Policy(halogen.Policy[Post, User]{ViewAny: Staff, Create: Staff, Update: StaffOnPost, Delete: StaffOnPost}).
		Table(func(p *Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		Form(build)

	return halogen.NewPanel("admin", Staff).Renderer(halogentest.NewFixtureRenderer()).Resources(posts)
}

// Each field points to a column, and a section lays fields out.
func Example() {
	panel := Panel(func(p *Post) *form.Form {
		return form.New(
			form.NewSection("Post").Icon(schema.IconNewspaper).Schema(
				form.NewTextInput(&p.Title).Required().MaxLength(255),
				form.NewTextarea(&p.Summary).Rows(3),
			),
			form.NewSelect(&p.Status).EnumOptions(StatusDraft, StatusPublished).Required(),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}
