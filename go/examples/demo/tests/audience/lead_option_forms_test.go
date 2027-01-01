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
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

func plannedLeads() []*form.MorphToSelectType {
	return []*form.MorphToSelectType{
		form.NewMorphToSelectType(func(p *models.Post) *string { return &p.Title }),
		form.NewMorphToSelectType(func(m *models.Meetup) *string { return &m.Title }).CreateOptionForm().EditOptionForm(),
	}
}

type announced struct {
	MeetupID int64          `json:"meetup_id"`
	Meetup   *models.Meetup `json:"meetup,omitzero" model:"belongs_to"`
}

func announcement(in *announced) []form.Component {
	return []form.Component{form.NewSelect(&in.MeetupID).Relationship(&in.Meetup, &in.Meetup.Title).CreateOptionForm()}
}

// announce announces a meetup in an issue.
type announce struct{}

func (announce) Definition(d *action.Definition[models.Issue, announced]) *action.Definition[models.Issue, announced] {
	return d.Schema(announcement)
}

func (announce) Authorize(context.Context, *models.User, *models.Issue) error { return nil }

func (announce) Handle(context.Context, *models.Issue, *models.User, announced) (*action.Result, error) {
	return nil, nil
}

// announceSelected announces a meetup in each selected issue.
type announceSelected struct{}

func (announceSelected) Definition(d *action.Definition[models.Issue, announced]) *action.Definition[models.Issue, announced] {
	return d.Schema(announcement)
}

func (announceSelected) Authorize(context.Context, *models.User, *models.Issue) error { return nil }

func (announceSelected) Handle(context.Context, *models.Issue, *models.User, announced) error {
	return nil
}

// announceNext announces a meetup in the next issue.
type announceNext struct{}

func (announceNext) Definition(d *action.Definition[struct{}, announced]) *action.Definition[struct{}, announced] {
	return d.Schema(announcement)
}

func (announceNext) Authorize(context.Context, *models.User) error { return nil }

func (announceNext) Handle(context.Context, *models.User, announced) (*action.Result, error) {
	return nil, nil
}

// The option forms of a polymorphic relationship's type, which The Forge
// places nowhere: the issue's lead picks a post from the posts' table, and a
// meetup is planned on its own pages before an issue announces it. A leads
// panel of this test's own lets an issue's lead, each block of an issue's
// sections and the modals of the issues' actions create a meetup and edit the
// one they chose, through the meetups' resource.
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
			return form.New(form.NewMorphToSelect(&i.Lead, plannedLeads()...))
		}).
		Table(func(i *models.Issue) *table.Table { return table.New(table.NewTextColumn(&i.Subject)) }).
		IndexHeaderActions(action.NewResourceAction(announceNext{})).
		RecordActions(action.NewRecordAction(announce{})).
		ToolbarActions(action.NewBulkAction(announceSelected{}))
	rundowns := users.NewResource[rundown]().Slug("rundowns").WithoutCreatePage().
		Policy(halogen.Policy[rundown, models.User]{
			Owner:   "PlannedRundownPolicy",
			ViewAny: allow,
			Create:  deny,
			Update:  func(*rundown) auth.Ability[models.User] { return allow() },
			Delete:  func(*rundown) auth.Ability[models.User] { return deny() },
		}).
		Form(func(r *rundown) *form.Form {
			return form.New(form.NewBuilder(&r.Sections).Block(form.NewBuilderBlock("pick", func(p *pickBlock) []form.Component {
				return []form.Component{form.NewMorphToSelect(&p.Lead, plannedLeads()...)}
			})))
		}).
		Table(func(r *rundown) *table.Table { return table.New(table.NewTextColumn(&r.Subject)) })
	lineups := users.NewResource[lineup]().Slug("lineups").WithoutCreatePage().
		Policy(halogen.Policy[lineup, models.User]{
			Owner:   "PlannedLineupPolicy",
			ViewAny: allow,
			Create:  deny,
			Update:  func(*lineup) auth.Ability[models.User] { return allow() },
			Delete:  func(*lineup) auth.Ability[models.User] { return deny() },
		}).
		Form(func(l *lineup) *form.Form { return form.New(form.NewTextInput(&l.Name).Required()) }).
		Table(func(l *lineup) *table.Table { return table.New(table.NewTextColumn(&l.Name)) }).
		RelationManagers(users.NewRelationManager(func(l *lineup) *[]models.Issue { return &l.Issues }).
			Form(func(i *models.Issue) *form.Form {
				return form.New(form.NewMorphToSelect(&i.Lead, plannedLeads()...))
			}).
			Table(func(i *models.Issue) *table.Table { return table.New(table.NewTextColumn(&i.Subject)) }).
			RecordActions(action.NewRecordAction(announce{})).
			ToolbarActions(action.NewBulkAction(announceSelected{})))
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
	panel := halogen.NewPanel("leads", policies.ViewPanel).Renderer(renderer).Resources(issues, rundowns, lineups, meetups, posts)

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
}

func TestALeadAndABlockCreateAndEditAMeetupThroughTheMeetupsResource(t *testing.T) {
	for name, place := range map[string]struct{ page, field, component string }{
		"the form's own": {"issues", "lead_id", "0.children.1"},
		"a block's":      {"rundowns", "sections.pick.lead_id", "0.blocks.0.children.0.children.1"},
	} {
		t.Run(name, func(t *testing.T) { plansALead(t, place.page, place.field, place.component) })
	}
}

func plansALead(t *testing.T, page, field, component string) {
	client := leads(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	member := tests.Hire(t, ctx, models.RoleEditor, "leads@forge.test")
	issue := models.Issue{PublicationID: forge.ID, Number: 105, Subject: "Next week", Sections: db.NewJSON([]models.IssueSection{})}
	if err := model.Create(ctx, &issue); err != nil {
		t.Fatal(err)
	}
	editor := tests.AsUser(client, member)
	edit := "/leads/" + page + "/" + strconv.FormatInt(issue.ID, 10) + "/edit"
	fields := "/leads/" + page + "/fields/" + field + "/option-form"

	// The record select opens the meetups' forms while its type is a meetup,
	// and none for a post.
	lead := editor.Get(edit).AssertOK().Prop[map[string]any]("resource.form.components." + component)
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
	editor.From(edit).WithHeader("If-Match", "*").PatchJSON(fields+key+"?parent=meetup", map[string]any{"title": "Rust Hanoi #13", "starts_at": starts.Format(time.RFC3339)}).
		AssertOK().
		AssertFlash("option.value", strconv.FormatInt(planned.ID, 10)).
		AssertFlash("option.label", "Rust Hanoi #13")
	renamed, err := model.Query[models.Meetup]().WhereEq("id", planned.ID).First(ctx)
	if err != nil || renamed.Title != "Rust Hanoi #13" {
		t.Errorf("the meetup is %+v: %v", renamed, err)
	}
	editor.GetJSON(fields + key + "?parent=post").AssertForbidden()
}

func TestTheModalOfEveryActionCreatesAMeetup(t *testing.T) {
	client := leads(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	editor := tests.AsUser(client, tests.Hire(t, ctx, models.RoleEditor, "leads@forge.test"))
	issue := models.Issue{PublicationID: forge.ID, Number: 105, Subject: "Next week", Sections: db.NewJSON([]models.IssueSection{})}
	if err := model.Create(ctx, &issue); err != nil {
		t.Fatal(err)
	}
	key, title := strconv.FormatInt(issue.ID, 10), "/leads/lineups/"+strconv.FormatInt(forge.ID, 10)
	issues := title + "/relations/issues/"
	for _, place := range [][2]string{
		{"/leads/issues", "/leads/issues/" + key + "/actions/announce"},
		{"/leads/issues", "/leads/issues/actions/announce-next"},
		{"/leads/issues", "/leads/issues/bulk-actions/announce-selected"},
		{title + "/edit", issues + key + "/actions/announce"},
		{title + "/edit", issues + "bulk-actions/announce-selected"},
	} {
		field := place[1] + "/fields/meetup_id/option-form"
		answer := editor.GetJSON(field).AssertOK()
		var modal schema.OptionForm
		if err := json.Unmarshal([]byte(answer.Body), &modal); err != nil || modal.Heading != "Create meetup" {
			t.Errorf("the modal at %s is %q: %v", field, modal.Heading, err)
		}
		editor.From(place[0]).PostJSON(field, map[string]any{"title": field, "starts_at": "2027-04-08T11:30:00Z"}).
			AssertOK().
			AssertFlash("option.label", field)
		planned, err := model.Query[models.Meetup]().WhereEq("title", field).First(ctx)
		if err != nil {
			t.Fatal(err)
		}
		// The select doesn't edit its options.
		editor.GetJSON(field + "/" + strconv.FormatInt(planned.ID, 10)).AssertForbidden()
	}

	lead := issues + "fields/lead_id/option-form"
	editor.GetJSON(lead + "?parent=meetup").AssertOK()
	editor.From(title+"/edit").PostJSON(lead+"?parent=meetup", map[string]any{"title": "Rust Hanoi #14", "starts_at": "2027-04-08T11:30:00Z"}).
		AssertOK().
		AssertFlash("option.label", "Rust Hanoi #14")
}
