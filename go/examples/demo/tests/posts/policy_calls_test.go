package posts

import (
	"context"
	"strings"
	"sync"
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"

	"demo/bootstrap"
	"demo/models"
	"demo/tests"
)

// The panel's AuthorizeFunc runs before each of its policy checks, so it counts them.
func counting(t *testing.T, count func(ability halogen.PolicyAbility)) *laraveltest.Client {
	t.Helper()
	var mu sync.Mutex
	options := bootstrap.Options()
	for _, pkg := range options.Packages {
		if panel, ok := pkg.(*halogen.Panel[models.User]); ok && panel.ID() == "admin" {
			panel.AuthorizeFunc(func(_ context.Context, _ *models.User, ability halogen.PolicyAbility) (*bool, error) {
				mu.Lock()
				defer mu.Unlock()
				count(ability)
				return nil, nil
			})
		}
	}

	return tests.NewOf(t, options)
}

// A post's abilities, its actions' states, the bulk actions that take it, its pages' sub-navigation and its discussion all
// read the same answers.
func TestAPageAsksThePolicyOnceAboutEachPostAndAbility(t *testing.T) {
	asked := map[string]int{}
	editor := tests.As(t, counting(t, func(ability halogen.PolicyAbility) {
		if ability.TakesRecord && strings.HasPrefix(ability.Name, "PostPolicy::") {
			asked[ability.Name]++
		}
	}), models.RoleEditor)

	for _, page := range []struct {
		path                 string
		view, update, delete int
	}{
		{"/admin/forge/posts?per_page=50", 50, 50, 50},
		{"/admin/forge/posts/1", 1, 1, 0},
		{"/admin/forge/posts/1/edit", 1, 1, 1},
		{"/admin/forge/posts/1/comments", 1, 1, 0},
	} {
		clear(asked)
		editor.Get(page.path).AssertOK()
		for ability, times := range map[string]int{"view": page.view, "update": page.update, "delete": page.delete} {
			if count := asked["PostPolicy::"+ability]; count != times {
				t.Errorf("%s asks for %s %d times, want %d", page.path, ability, count, times)
			}
		}
	}
}

// The sidebar, the archive, the header's actions, the comments' form that picks a post and the pages themselves ask whether
// the user lists and creates posts.
func TestAPageAsksAPolicyOnceAboutItsUser(t *testing.T) {
	asked := map[string]int{}
	editor := tests.As(t, counting(t, func(ability halogen.PolicyAbility) {
		if !ability.TakesRecord && (strings.HasPrefix(ability.Name, "PostPolicy::") || strings.HasPrefix(ability.Name, "CommentPolicy::")) {
			asked[ability.Name]++
		}
	}), models.RoleEditor)

	for _, path := range []string{
		"/admin/forge",
		"/admin/forge/posts",
		"/admin/forge/posts/1",
		"/admin/forge/posts/1/comments",
		"/admin/forge/comments?tab=pending",
	} {
		clear(asked)
		editor.Get(path).AssertOK()
		for _, ability := range []string{"PostPolicy::view_any", "PostPolicy::create", "CommentPolicy::view_any", "CommentPolicy::create"} {
			if asked[ability] != 1 {
				t.Errorf("%s asks for %s %d times, want once", path, ability, asked[ability])
			}
		}
	}
}
