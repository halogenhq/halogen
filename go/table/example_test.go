package table_test

import (
	"context"
	"fmt"
	"strconv"
	"time"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

type Post struct {
	ID          int64      `json:"id"`
	Title       string     `json:"title"`
	Status      string     `json:"status"`
	Featured    bool       `json:"featured"`
	PublishedAt *time.Time `json:"published_at"`
	Cover       *string    `json:"cover"`
	AuthorID    int64      `json:"author_id"`
	Author      *Author    `json:"author,omitzero" model:"belongs_to"`
	// What NewCountTextColumn loads for Comments.
	Comments      []Comment `json:"comments,omitzero" model:"has_many"`
	CommentsCount *int64    `json:"comments_count,omitzero" model:"count"`
}

type Author struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type Comment struct {
	ID     int64 `json:"id"`
	PostID int64 `json:"post_id"`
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

// Panel returns the blog's panel, whose posts build writes the table of.
func Panel(build func(p *Post) *table.Table) *halogen.Panel[User] {
	posts := halogen.For[User]().NewResource[Post]().
		Policy(halogen.Policy[Post, User]{ViewAny: Staff, Create: Staff, Update: StaffOnPost, Delete: StaffOnPost}).
		Table(build)

	return halogen.NewPanel("admin", Staff).Renderer(halogentest.NewFixtureRenderer()).Resources(posts)
}

// Each column points to one of the model's.
func Example() {
	panel := Panel(func(p *Post) *table.Table {
		return table.New(
			table.NewTextColumn(&p.Title).Searchable().Sortable(),
			table.NewTextColumn(&p.Status).Badge(),
			table.NewTextColumn(&p.PublishedAt).Since().Sortable(),
		).DefaultSort(&p.PublishedAt, table.SortDirectionDesc)
	})

	fmt.Println(panel.Check())
	// Output: <nil>
}
