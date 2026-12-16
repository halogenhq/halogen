package entries_test

import (
	"context"
	"fmt"
	"strconv"
	"time"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

type Post struct {
	ID          int64      `json:"id"`
	Title       string     `json:"title"`
	Content     string     `json:"content"`
	PublishedAt *time.Time `json:"published_at"`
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

// Panel returns the blog's panel, whose posts build writes the infolist of.
func Panel(build func(p *Post) *entries.Infolist) *halogen.Panel[User] {
	posts := halogen.For[User]().NewResource[Post]().
		Policy(halogen.Policy[Post, User]{
			ViewAny: Staff,
			Create:  Staff,
			View:    StaffOnPost,
			Update:  StaffOnPost,
			Delete:  StaffOnPost,
		}).
		Table(func(p *Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		Infolist(build)

	return halogen.NewPanel("admin", Staff).Renderer(halogentest.NewFixtureRenderer()).Resources(posts)
}

// Each entry points to a column, and the form's layouts hold entries too.
func Example() {
	panel := Panel(func(p *Post) *entries.Infolist {
		return entries.New(
			entries.NewTextEntry(&p.Title),
			entries.NewTextEntry(&p.PublishedAt).DateTime().Placeholder("Not published"),
			form.NewSection("Content").Schema(entries.NewTextEntry(&p.Content).Markdown()),
		)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}
