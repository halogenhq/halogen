package action_test

import (
	"context"
	"fmt"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type Post struct {
	ID        int64  `json:"id"`
	Title     string `json:"title"`
	Published bool   `json:"published"`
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

// Posts returns the blog's posts, with the built-in actions.
func Posts() *halogen.Resource[Post, User] {
	return halogen.For[User]().NewResource[Post]().
		Policy(halogen.Policy[Post, User]{ViewAny: Staff, Create: Staff, Update: StaffOnPost, Delete: StaffOnPost}).
		Form(func(p *Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
}

// Panel returns the blog's panel of posts.
func Panel(posts *halogen.Resource[Post, User]) *halogen.Panel[User] {
	return halogen.NewPanel("admin", Staff).Renderer(halogentest.NewFixtureRenderer()).Resources(posts)
}

// Publish puts a post on the blog.
type Publish struct{}

func (Publish) Definition(d *action.Definition[Post, struct{}]) *action.Definition[Post, struct{}] {
	return d.Icon(schema.IconSend).Color(schema.ColorSuccess).RequiresConfirmation()
}

func (Publish) Authorize(ctx context.Context, user *User, post *Post) error {
	return StaffOnPost(post)(ctx, user)
}

func (Publish) Handle(ctx context.Context, post *Post, _ *User, _ struct{}) (*action.Result, error) {
	return action.Success("Published."), model.Update(ctx, post, db.Values{"published": true})
}

// An action is a type, which a resource lists beside the built-in ones.
func Example() {
	posts := Posts().RecordActions(action.NewRecordAction(Publish{}), action.NewEditAction(), action.NewDeleteAction())

	fmt.Println(Panel(posts).Check())
	// Output: <nil>
}
