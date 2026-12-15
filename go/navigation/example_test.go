package navigation_test

import (
	"context"
	"fmt"
	"strconv"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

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

// An item joins its group by the group's label.
func Example() {
	panel := halogen.NewPanel("admin", Staff).
		Renderer(halogentest.NewFixtureRenderer()).
		NavigationGroups(
			navigation.NewGroup("Newsroom").Icon(schema.IconNewspaper).Collapsible(),
			navigation.NewGroup("Administration").Collapsed(),
		).
		NavigationItems(
			navigation.NewItem[User]("Analytics").URL("https://analytics.example").Group("Administration").OpenURLInNewTab(),
		)

	fmt.Println(panel.Check())
	// Output: <nil>
}
