package comments

import (
	"net/http"
	"strconv"
	"testing"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestASelectionOfEveryCommentLeavesOutFiveHundredAtMost(t *testing.T) {
	client := tests.New(t)
	api := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", tests.Staff(t, client.Context(), models.RoleModerator)).
		Scopes(ai.ScopeRead, ai.ScopeActions)
	except := make([]string, 501)
	for i := range except {
		except[i] = strconv.Itoa(i + 1)
	}
	halogentest.AssertProblem(t, api.Action[admin.ApproveSelected](map[string]any{"selection": map[string]any{"all": true, "tab": "pending", "except": except}}),
		http.StatusUnprocessableEntity, "/selection")
}
