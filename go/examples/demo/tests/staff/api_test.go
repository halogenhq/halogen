package staff

import (
	"net/http"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/broadcasttest"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A script that takes a staff member off the drafts that they review, or gives
// them a beat, and the credentials that the newsroom's API takes. The Forge
// opens none of its staff's managers to its API, so the resources are this
// test's.

// withReviewers adds the reviewers to the admin panel, whose API opens their
// reviews, under the staff's policy.
func withReviewers(_ testing.TB, options *laravel.Options) {
	reviewers := panels.NewResource[models.User]().Slug("reviewers").WithoutTenantScope().WithoutCreatePage().
		Policy(Policy[models.User]{
			Owner:   "UserPolicy",
			ViewAny: policies.ViewAnyStaff, Create: policies.InviteStaff, View: policies.ViewStaffMember,
			Update: policies.UpdateStaffMember, Delete: policies.DeleteStaffMember,
		}).
		Form(func(u *models.User) *form.Form { return form.New(form.NewTextInput(&u.Name).Required()) }).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) }).
		RelationManagers(admin.Reviews()).
		API(func(u *models.User) *api.Access { return api.NewReadAccess().RelationManager(&u.ReviewedPosts) })
	for _, pkg := range options.Packages {
		if panel, ok := pkg.(*halogen.Panel[models.User]); ok && panel.ID() == "admin" {
			panel.Resources(reviewers)
		}
	}
}

// withCorrespondents adds the correspondents to the admin panel, whose API
// gives them their beats, under the staff's policy.
func withCorrespondents(_ testing.TB, options *laravel.Options) {
	correspondents := panels.NewResource[models.User]().Slug("correspondents").WithoutTenantScope().WithoutCreatePage().
		Policy(Policy[models.User]{
			Owner:   "UserPolicy",
			ViewAny: policies.ViewAnyStaff, Create: policies.InviteStaff, View: policies.ViewStaffMember,
			Update: policies.UpdateStaffMember, Delete: policies.DeleteStaffMember,
		}).
		Form(func(u *models.User) *form.Form { return form.New(form.NewTextInput(&u.Name).Required()) }).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) }).
		RelationManagers(admin.Beats()).
		API(func(u *models.User) *api.Access { return api.NewReadAccess().RelationManager(&u.Categories) })
	for _, pkg := range options.Packages {
		if panel, ok := pkg.(*halogen.Panel[models.User]); ok && panel.ID() == "admin" {
			panel.Resources(correspondents)
		}
	}
}

// A script fills a beat's join row through the attach's input, which the
// attach modal's form checks as it does on the page.
func TestAScriptAttachesABeatWithItsJoinRow(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withCorrespondents))
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	chief := tests.Staff(t, ctx, models.RoleAdmin)
	correspondent := tests.Staff(t, ctx, models.RoleAuthor)
	releases := models.Category{PublicationID: forge.ID, Name: "Release notes", Slug: "release-notes"}
	if err := model.Create(ctx, &releases); err != nil {
		t.Fatal(err)
	}
	script := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", chief).Scopes(ai.ScopeRead, ai.ScopeWrite)
	relation := "/correspondents/" + strconv.FormatInt(correspondent.ID, 10) + "/relationships/categories"

	// A start that isn't a date is refused, and nothing is attached.
	refused := script.Request(http.MethodPost, relation, map[string]any{"keys": []int64{releases.ID}, "input": map[string]any{"since": "next spring"}})
	halogentest.AssertProblem(t, refused, http.StatusUnprocessableEntity, "/input/since")
	script.Request(http.MethodPost, relation, map[string]any{"keys": []int64{releases.ID}, "input": map[string]any{"lead_editor": true, "since": "2026-12-01"}}).AssertNoContent()

	var rows []struct {
		CategoryID int64      `db:"category_id"`
		LeadEditor bool       `db:"lead_editor"`
		Since      *date.Date `db:"since"`
	}
	if err := db.Table("category_user").WhereEq("user_id", correspondent.ID).GetInto(ctx, &rows); err != nil {
		t.Fatal(err)
	}
	if len(rows) != 1 || rows[0].CategoryID != releases.ID || !rows[0].LeadEditor || rows[0].Since == nil || rows[0].Since.String() != "2026-12-01" {
		t.Fatalf("the correspondent's beats are %+v", rows)
	}
}

// The reviews' rows release one draft at a time, and the API releases each of
// its keys as a row does.
func TestTheDraftsThatAScriptReleasesAreToldInOneEvent(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withReviewers))
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	reviewer := tests.Staff(t, ctx, models.RoleAuthor)
	var reviewed []int64
	for _, title := range []string{"Rust 1.92 lands", "Go 1.27 lands"} {
		reviewed = append(reviewed, draft(t, ctx, editor, reviewer, title).ID)
	}
	broadcasts := broadcasttest.New(client)
	script := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", editor).Scopes(ai.ScopeRead, ai.ScopeWrite)
	relation := "/reviewers/" + strconv.FormatInt(reviewer.ID, 10) + "/relationships/reviewed_posts"

	// Naming no record releases none.
	halogentest.AssertProblem(t, script.Request(http.MethodDelete, relation, map[string]any{"keys": []int64{}}), http.StatusUnprocessableEntity, "/keys")
	script.Request(http.MethodDelete, relation, map[string]any{"keys": reviewed}).AssertOK()

	for _, key := range reviewed {
		if post := client.Find[models.Post](key); post.ReviewerID != nil {
			t.Errorf("%s still has its reviewer", post.Title)
		}
	}
	var told [][]any
	for _, sent := range broadcasts.Named("RecordsChanged") {
		keys, _ := sent.Payload()["keys"].([]any)
		told = append(told, keys)
	}
	if len(told) != 1 || len(told[0]) != len(reviewed) {
		t.Errorf("the release is told as %v", told)
	}
	// A read token releases nothing.
	halogentest.AssertProblemStatus(t, halogentest.NewAPI(t, client, "admin", "/admin/forge/api", editor).Request(http.MethodDelete, relation, map[string]any{"keys": reviewed}), http.StatusForbidden)
}
