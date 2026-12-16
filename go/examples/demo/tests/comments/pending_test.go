package comments

import (
	"strings"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestPendingInTheHeaderLeadsAModeratorBackToTheQueueWithItsCountAfterThePage(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)

	list := moderator.Get(queue+"?tab=approved").AssertOK().
		AssertProp("headerActions.0.name", "pending").
		AssertProp("headerActions.0.countBadge", true).
		AssertPropMissing("actionStates.pending.badge").
		AssertPropMissing("actionBadges").
		AssertDeferredIn("default", "actionBadges", "tabCounts")
	halogentest.AssertHeaderActionVisible(t, list, "pending")
	if url := list.Prop[string]("actionStates.pending.url"); !strings.HasSuffix(url, queue+"?tab=pending") {
		t.Errorf("Pending opens %s", url)
	}
	list.ReloadOnly("actionBadges").AssertProp("actionBadges", map[string]any{"pending": map[string]any{"label": "40", "color": "warning"}})

	// An empty queue has no count.
	if _, err := model.Query[models.Comment]().WhereEq("status", models.CommentStatusPending).Update(client.Context(), map[string]any{"status": models.CommentStatusApproved}); err != nil {
		t.Fatal(err)
	}
	moderator.Get(queue+"?tab=approved").ReloadOnly("actionBadges").AssertProp("actionBadges", map[string]any{})

	// A viewer, who moderates nothing, isn't led to the queue.
	viewed := tests.As(t, client, models.RoleViewer).Get(queue + "?tab=approved").AssertOK()
	halogentest.AssertHeaderActionHidden(t, viewed, "pending")
	viewed.ReloadOnly("actionBadges").AssertPropMissing("actionBadges")
}
