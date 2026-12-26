package audience

import (
	"context"
	"encoding/json/v2"
	"strconv"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The option forms of a polymorphic relationship's type, which The Forge
// places nowhere: the issue's lead picks a post from the posts' table, and a
// meetup is planned on its own pages before an issue announces it. A leads
// panel of this test's own lets an issue's lead create a meetup and edit the
// one it chose, through the meetups' resource.
func leads(t *testing.T) *laraveltest.Client {
	allow := func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }
	deny := func() auth.Ability[models.User] {
		return func(context.Context, *models.User) error { return auth.Deny("") }
	}
	users := halogen.For[models.User]()
	issues := users.NewResource[models.Issue]().Slug("issues").WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[models.Issue, models.User]{
			Owner:   "LeadPolicy",
			ViewAny: allow,
			Create:  deny,
			Update:  func(*models.Issue) auth.Ability[models.User] { return allow() },
			Delete:  func(*models.Issue) auth.Ability[models.User] { return deny() },
		}).
		Form(func(i *models.Issue) *form.Form {
			return form.New(form.NewMorphToSelect(&i.Lead,
				form.NewMorphToSelectType(func(p *models.Post) *string { return &p.Title }),
				form.NewMorphToSelectType(func(m *models.Meetup) *string { return &m.Title }).CreateOptionForm().EditOptionForm(),
			))
		}).
		Table(func(i *models.Issue) *table.Table { return table.New(table.NewTextColumn(&i.Subject)) })
	meetups := users.NewResource[models.Meetup]().Slug("meetups").
		Policy(halogen.Policy[models.Meetup, models.User]{
			Owner:   "PlannedMeetupPolicy",
			ViewAny: allow,
			Create:  allow,
			Update:  func(*models.Meetup) auth.Ability[models.User] { return allow() },
			Delete:  func(*models.Meetup) auth.Ability[models.User] { return deny() },
		}).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title).Required(), form.NewDateTimePicker(&m.StartsAt).Required())
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	posts := users.NewResource[models.Post]().Slug("posts").WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[models.Post, models.User]{
			Owner:   "LeadPostPolicy",
			ViewAny: allow,
			Create:  deny,
			Update:  func(*models.Post) auth.Ability[models.User] { return deny() },
			Delete:  func(*models.Post) auth.Ability[models.User] { return deny() },
		}).
		Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("leads", policies.ViewPanel).Renderer(renderer).Resources(issues, meetups, posts)

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
}

func TestALeadCreatesAndEditsAMeetupThroughTheMeetupsResource(t *testing.T) {
	client := leads(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	member := tests.Hire(t, ctx, models.RoleEditor, "leads@forge.test")
	issue := models.Issue{PublicationID: forge.ID, Number: 105, Subject: "Next week", Sections: db.NewJSON([]models.IssueSection{})}
	if err := model.Create(ctx, &issue); err != nil {
		t.Fatal(err)
	}
	editor := tests.AsUser(client, member)
	edit := "/leads/issues/" + strconv.FormatInt(issue.ID, 10) + "/edit"
	fields := "/leads/issues/fields/lead_id/option-form"

	// The record select opens the meetups' forms while its type is a meetup,
	// and none for a post.
	lead := editor.Get(edit).AssertOK().Prop[map[string]any]("resource.form.components.0.children.1")
	modals, err := json.Marshal(lead["typeModals"], json.Deterministic(true))
	if err != nil || lead["name"] != "lead_id" || string(modals) != `{"meetup":{"createOptionForm":true,"editOptionForm":true}}` {
		t.Errorf("the lead's record select is %v", lead)
	}
	answer := editor.GetJSON(fields + "?parent=meetup").AssertOK()
	var modal schema.OptionForm
	if err := json.Unmarshal([]byte(answer.Body), &modal); err != nil || modal.Heading != "Create meetup" || modal.ResourceURL != "/leads/meetups" {
		t.Errorf("the create modal is %q at %q: %v", modal.Heading, modal.ResourceURL, err)
	}
	editor.GetJSON(fields + "?parent=post").AssertForbidden()

	// The meetup saves through its resource, and the select chooses it by
	// its title.
	starts := time.Date(2027, time.April, 8, 11, 30, 0, 0, time.UTC)
	editor.From(edit).PostJSON(fields+"?parent=meetup", map[string]any{"title": "Rust Hanoi #12", "starts_at": starts.Format(time.RFC3339)}).
		AssertOK().
		AssertFlash("option.label", "Rust Hanoi #12")
	planned, err := model.Query[models.Meetup]().WhereEq("title", "Rust Hanoi #12").First(ctx)
	if err != nil || !planned.StartsAt.Equal(starts) {
		t.Fatalf("the meetup that the modal created is %+v: %v", planned, err)
	}
	key := "/" + strconv.FormatInt(planned.ID, 10)
	answer = editor.GetJSON(fields + key + "?parent=meetup").AssertOK()
	if err := json.Unmarshal([]byte(answer.Body), &modal); err != nil || modal.Heading != "Edit meetup" {
		t.Errorf("the edit modal is %q: %v", modal.Heading, err)
	}
	editor.From(edit).PatchJSON(fields+key+"?parent=meetup", map[string]any{"title": "Rust Hanoi #13", "starts_at": starts.Format(time.RFC3339)}).
		AssertOK().
		AssertFlash("option.value", strconv.FormatInt(planned.ID, 10)).
		AssertFlash("option.label", "Rust Hanoi #13")
	renamed, err := model.Query[models.Meetup]().WhereEq("id", planned.ID).First(ctx)
	if err != nil || renamed.Title != "Rust Hanoi #13" {
		t.Errorf("the meetup is %+v: %v", renamed, err)
	}
	editor.GetJSON(fields + key + "?parent=post").AssertForbidden()
}
