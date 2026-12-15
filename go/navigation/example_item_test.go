package navigation_test

import (
	"context"
	"fmt"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/navigation"
)

// An item leads where its URLFunc sends the user, and shows to those whom
// its ability allows.
func ExampleItem_Resolve() {
	drafts := navigation.NewItem[User]("My drafts").
		URLFunc(func(_ context.Context, user *User) (string, error) {
			return "/admin/posts?author=" + user.AuthIdentifier(), nil
		}).
		Group("Newsroom").
		VisibleFor(Staff)

	for _, user := range []*User{{ID: 7, IsStaff: true}, {ID: 8}} {
		item, group, visible, err := drafts.Resolve(auth.WithUser(context.Background(), user))
		if err != nil {
			fmt.Println(err)
		} else if visible {
			fmt.Println(group.Key(), item.Label, item.URL)
		} else {
			fmt.Println("hidden from user", user.ID)
		}
	}
	// Output:
	// Newsroom My drafts /admin/posts?author=7
	// hidden from user 8
}

// A group's schema is what the sidebar receives of it.
func ExampleGroup_Schema() {
	group := navigation.NewGroup("Administration").Collapsed().Schema(context.Background())

	fmt.Println(*group.Label, *group.Collapsible, *group.Collapsed)
	// Output: Administration true true
}
