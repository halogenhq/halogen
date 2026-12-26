package widgets_test

import (
	"context"
	"fmt"
	"strconv"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

type Post struct {
	ID          int64      `json:"id"`
	Views       int64      `json:"views"`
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

// Panel returns the blog's panel, whose home page shows widget.
func Panel(widget *widgets.Item) *halogen.Panel[User] {
	home := halogen.For[User]().NewDashboard[struct{}]("").Widgets(widget)

	return halogen.NewPanel("admin", Staff).Renderer(halogentest.NewFixtureRenderer()).Dashboards(home)
}

// Limits is what the blog's plan allows.
type Limits struct{}

func (Limits) Content(context.Context, *widgets.Context[User, struct{}]) (*widgets.StatsOverview, error) {
	return widgets.NewStatsOverview(
		widgets.NewStat("Authors", 5).Icon(schema.IconUsers),
		widgets.NewStat("Plan", "Team"),
	), nil
}

// A widget is a type, whose Content builds its stats for each request.
func ExampleNewStatsOverview() {
	fmt.Println(Panel(widgets.New(Limits{})).Check())
	// Output: <nil>
}

// Readers is how often the last month's posts were read.
type Readers struct{}

func (Readers) Content(ctx context.Context, _ *widgets.Context[User, struct{}]) (*widgets.StatsOverview, error) {
	views, err := widgets.NewStatAggregate(model.Query[Post]()).
		ComparePrevious(func(p *Post) **time.Time { return &p.PublishedAt }, 30).
		Label("Views").
		Sum(ctx, func(p *Post) *int64 { return &p.Views })
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(views), nil
}

// The database adds up a column, and the stat compares it with the 30 days before.
func ExampleNewStatAggregate() {
	fmt.Println(Panel(widgets.New(Readers{})).Check())
	// Output: <nil>
}
