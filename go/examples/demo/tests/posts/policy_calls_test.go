package posts

import (
	"context"
	"strings"
	"sync"
	"testing"

	"halogenhq.dev/halogen"

	"demo/bootstrap"
	"demo/models"
	"demo/tests"
)

// The panel's AuthorizeFunc runs before each of its policy checks, so it counts them. A post's abilities, its actions'
// states, the bulk actions that take it, its pages' sub-navigation and its discussion all read the same answers.
func TestAPageAsksThePolicyOnceAboutEachPostAndAbility(t *testing.T) {
	var mu sync.Mutex
	asked := map[string]int{}
	options := bootstrap.Options()
	for _, pkg := range options.Packages {
		if panel, ok := pkg.(*halogen.Panel[models.User]); ok && panel.ID() == "admin" {
			panel.AuthorizeFunc(func(_ context.Context, _ *models.User, ability halogen.PolicyAbility) (*bool, error) {
				mu.Lock()
				defer mu.Unlock()
				if ability.TakesRecord && strings.HasPrefix(ability.Name, "PostPolicy::") {
					asked[ability.Name]++
				}
				return nil, nil
			})
		}
	}
	client := tests.NewOf(t, options)
	editor := tests.As(t, client, models.RoleEditor)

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
