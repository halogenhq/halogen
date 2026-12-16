package comments

import (
	"net/http"
	"slices"
	"strconv"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// The moderators' hourly sweep through the newsroom's HTTP API: Chi Vo's
// script approves the pending comments, all but the ones it flags, in one
// call with her personal access token, and hears what it did with each.

func TestTheSweepApprovesEveryPendingCommentButTheFlaggedOnes(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	post := publicPost(t, ctx, "Rust 1.92 lands", nil)
	comment := func(status models.CommentStatus) models.Comment {
		t.Helper()
		c := models.Comment{PostID: post.ID, AuthorName: "Zephyrine Do", AuthorEmail: "zephyrine@example.com", Body: "Zephyrine's take on the release.", Status: status}
		if err := model.Create(ctx, &c); err != nil {
			t.Fatal(err)
		}
		return c
	}
	var pending []models.Comment
	for range 4 {
		pending = append(pending, comment(models.CommentStatusPending))
	}
	spam := comment(models.CommentStatusSpam)
	flagged, trusted := pending[:2], pending[2:]

	response := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", tests.Staff(t, ctx, models.RoleModerator)).
		Scopes(ai.ScopeRead, ai.ScopeActions).
		Action[admin.ApproveSelected](map[string]any{
		"selection": map[string]any{
			"all":    true,
			"read":   "pending",
			"search": "Zephyrine",
			"except": []string{strconv.FormatInt(flagged[0].ID, 10), strconv.FormatInt(flagged[1].ID, 10)},
		},
	}).AssertOK()
	var outcomes []string
	for _, record := range response.JSON[struct {
		Records []struct {
			Key     string `json:"key"`
			Outcome string `json:"outcome"`
		} `json:"records"`
	}]().Records {
		outcomes = append(outcomes, record.Key+" "+record.Outcome)
	}
	slices.Sort(outcomes)
	var expected []string
	for _, c := range trusted {
		expected = append(expected, strconv.FormatInt(c.ID, 10)+" succeeded")
	}
	slices.Sort(expected)
	if !slices.Equal(outcomes, expected) {
		t.Errorf("the sweep hears %q, not %q", outcomes, expected)
	}
	for _, c := range trusted {
		if status := client.Find[models.Comment](c.ID).Status; status != models.CommentStatusApproved {
			t.Errorf("a trusted comment is %s", status)
		}
	}
	for _, c := range flagged {
		if status := client.Find[models.Comment](c.ID).Status; status != models.CommentStatusPending {
			t.Errorf("a flagged comment is %s", status)
		}
	}
	if status := client.Find[models.Comment](spam.ID).Status; status != models.CommentStatusSpam {
		t.Errorf("the spam is %s", status)
	}
}

func TestTheSweepHearsWhichPartOfItsSelectionTheQueueDoesntTake(t *testing.T) {
	client := tests.New(t)
	api := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", tests.Staff(t, client.Context(), models.RoleModerator)).
		Scopes(ai.ScopeRead, ai.ScopeActions)

	// The queue keeps its pending comments under a tab, read, not a filter.
	halogentest.AssertProblem(t, api.Action[admin.ApproveSelected](map[string]any{"selection": map[string]any{"all": true, "filters": map[string]any{"status": "pending"}}}),
		http.StatusUnprocessableEntity, "/selection/filters/status")
	halogentest.AssertProblem(t, api.Action[admin.ApproveSelected](map[string]any{"selection": map[string]any{"all": true, "read": "trash"}}),
		http.StatusUnprocessableEntity, "/selection/read")
	halogentest.AssertProblem(t, api.Action[admin.ApproveSelected](map[string]any{"selection": map[string]any{"keys": []string{"1"}}, "input": "yes"}),
		http.StatusUnprocessableEntity, "/input")
	// A read token runs no action, whatever the user may do in the panel.
	before := client.Find[models.Comment](1).Status
	refused := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", tests.Staff(t, client.Context(), models.RoleModerator)).
		Action[admin.ApproveSelected](map[string]any{"selection": map[string]any{"keys": []string{"1"}}})
	halogentest.AssertProblemStatus(t, refused, http.StatusForbidden)
	if after := client.Find[models.Comment](1).Status; after != before {
		t.Errorf("the read token moved the comment from %s to %s", before, after)
	}
}
