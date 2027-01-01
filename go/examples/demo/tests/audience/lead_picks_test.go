package audience

import (
	"context"
	"encoding/json/v2"
	"errors"
	"reflect"
	"strconv"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

type pickBlock struct {
	LeadType *string `json:"lead_type"`
	LeadID   *int64  `json:"lead_id"`

	Lead models.Leadable `json:"lead,omitzero" model:"morph_to"`
}

type rundownSection struct {
	Type string    `json:"type"`
	Data pickBlock `json:"data"`
}

// rundown is an issue whose sections are picks.
type rundown struct {
	model.Model

	ID            int64                     `json:"id"`
	PublicationID int64                     `json:"publication_id"`
	Subject       string                    `json:"subject"`
	Sections      db.JSON[[]rundownSection] `json:"sections"`
	CreatedAt     time.Time                 `json:"created_at"`
	UpdatedAt     time.Time                 `json:"updated_at"`
}

func (rundown) TableName() string { return "issues" }

// lineup is a title with its issues.
type lineup struct {
	model.Model

	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Slug      string    `json:"slug"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Issues []models.Issue `json:"issues,omitzero" model:"has_many,foreign_key=publication_id"`
}

func (lineup) TableName() string { return "publications" }

func leadTypes() []*form.MorphToSelectType {
	return []*form.MorphToSelectType{
		form.NewMorphToSelectType(func(p *models.Post) *string { return &p.Title }),
		form.NewMorphToSelectType(func(m *models.Meetup) *string { return &m.Title }).
			Scope(func(query *model.Builder[models.Meetup]) *model.Builder[models.Meetup] {
				return query.WhereNull("cancelled_at")
			}),
	}
}

// A MorphToSelect in a list's items, which The Forge places nowhere: an
// issue leads with one post or meetup, and its stories are posts. A picks
// panel of this test's own lists leads in a builder's blocks over an issue's
// sections, and in the issues of a title as has-many items.
func picks(t *testing.T) *laraveltest.Client {
	allow := func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }
	deny := func() auth.Ability[models.User] {
		return func(context.Context, *models.User) error { return auth.Deny("") }
	}
	// The authors plan no meetups, so none of them picks one.
	plans := func() auth.Ability[models.User] {
		return func(_ context.Context, user *models.User) error {
			if user.Role == models.RoleAuthor {
				return auth.Deny("")
			}
			return nil
		}
	}
	users := halogen.For[models.User]()
	rundowns := users.NewResource[rundown]().Slug("rundowns").WithoutCreatePage().
		Policy(halogen.Policy[rundown, models.User]{
			Owner:   "RundownPolicy",
			ViewAny: allow,
			Create:  deny,
			Update:  func(*rundown) auth.Ability[models.User] { return allow() },
			Delete:  func(*rundown) auth.Ability[models.User] { return deny() },
		}).
		Form(func(r *rundown) *form.Form {
			return form.New(form.NewBuilder(&r.Sections).Block(form.NewBuilderBlock("pick", func(p *pickBlock) []form.Component {
				return []form.Component{form.NewMorphToSelect(&p.Lead, leadTypes()...)}
			})))
		}).
		Table(func(r *rundown) *table.Table { return table.New(table.NewTextColumn(&r.Subject)) })
	lineups := users.NewResource[lineup]().Slug("lineups").WithoutCreatePage().
		Policy(halogen.Policy[lineup, models.User]{
			Owner:   "LineupPolicy",
			ViewAny: allow,
			Create:  deny,
			Update:  func(*lineup) auth.Ability[models.User] { return allow() },
			Delete:  func(*lineup) auth.Ability[models.User] { return deny() },
		}).
		Form(func(l *lineup) *form.Form {
			return form.New(form.NewHasManyRepeater(&l.Issues).Schema(func(i *models.Issue) []form.Component {
				return []form.Component{
					form.NewTextInput(&i.Number).Required(),
					form.NewTextInput(&i.Subject).Required(),
					form.NewMorphToSelect(&i.Lead, leadTypes()...),
				}
			}))
		}).
		Table(func(l *lineup) *table.Table { return table.New(table.NewTextColumn(&l.Name)) })
	issues := users.NewResource[models.Issue]().Slug("issues").WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[models.Issue, models.User]{
			Owner:   "PickedIssuePolicy",
			ViewAny: allow,
			Create:  allow,
			Update:  func(*models.Issue) auth.Ability[models.User] { return allow() },
			Delete:  func(*models.Issue) auth.Ability[models.User] { return deny() },
		}).
		Form(func(i *models.Issue) *form.Form { return form.New(form.NewTextInput(&i.Subject).Required()) }).
		Table(func(i *models.Issue) *table.Table { return table.New(table.NewTextColumn(&i.Subject)) })
	posts := users.NewResource[models.Post]().Slug("posts").WithoutTenantScope().WithoutCreatePage().
		Policy(halogen.Policy[models.Post, models.User]{
			Owner:   "PickPostPolicy",
			ViewAny: allow,
			Create:  deny,
			Update:  func(*models.Post) auth.Ability[models.User] { return deny() },
			Delete:  func(*models.Post) auth.Ability[models.User] { return deny() },
		}).
		Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	meetups := users.NewResource[models.Meetup]().Slug("meetups").WithoutCreatePage().
		Policy(halogen.Policy[models.Meetup, models.User]{
			Owner:   "PickMeetupPolicy",
			ViewAny: plans,
			Create:  deny,
			Update:  func(*models.Meetup) auth.Ability[models.User] { return deny() },
			Delete:  func(*models.Meetup) auth.Ability[models.User] { return deny() },
		}).
		Form(func(m *models.Meetup) *form.Form { return form.New(form.NewTextInput(&m.Title).Required()) }).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("picks", policies.ViewPanel).Renderer(renderer).
		Resources(rundowns, lineups, issues, posts, meetups)

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
}

// pickedLeads returns a post and a meetup that may lead an issue, and a meetup that
// was called off, which leads none.
func pickedLeads(t *testing.T, ctx context.Context, title int64, writer int64) (models.Post, models.Meetup, models.Meetup) {
	t.Helper()
	post := models.Post{PublicationID: title, UserID: writer, Title: "Ownership in practice", Slug: "ownership-in-practice", Visibility: models.VisibilityPublic}
	starts := time.Date(2027, time.April, 8, 11, 30, 0, 0, time.UTC)
	called := time.Now().UTC()
	meetup := models.Meetup{Title: "Rust Hanoi #12", StartsAt: starts}
	calledOff := models.Meetup{Title: "Rust Hanoi #13", StartsAt: starts, CancelledAt: &called}
	if err := errors.Join(model.Create(ctx, &post), model.Create(ctx, &meetup), model.Create(ctx, &calledOff)); err != nil {
		t.Fatal(err)
	}

	return post, meetup, calledOff
}

func leadOption(kind string, key int64, label string) map[string]any {
	return map[string]any{"value": strconv.FormatInt(key, 10), "label": label, "parent": kind}
}

func marshalled(t *testing.T, value any) string {
	t.Helper()
	encoded, err := json.Marshal(value)
	if err != nil {
		t.Fatal(err)
	}

	return string(encoded)
}

func TestEachBlockPicksItsLeadAmongTheRecordsOfItsOwnType(t *testing.T) {
	client := picks(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	member := tests.Hire(t, ctx, models.RoleEditor, "picks@forge.test")
	writer := tests.Hire(t, ctx, models.RoleAuthor, "author.picks@forge.test")
	post, meetup, calledOff := pickedLeads(t, ctx, forge.ID, writer.ID)
	issue := rundown{PublicationID: forge.ID, Subject: "Next week"}
	picked := func(kind string, key int64) rundownSection {
		return rundownSection{Type: "pick", Data: pickBlock{LeadType: &kind, LeadID: &key}}
	}
	sections := []rundownSection{picked("meetup", meetup.ID), picked("post", post.ID)}
	created := models.Issue{PublicationID: forge.ID, Number: 106, Subject: issue.Subject, Sections: db.NewJSON([]models.IssueSection{})}
	if err := model.Create(ctx, &created); err != nil {
		t.Fatal(err)
	}
	if _, err := model.Query[rundown]().WhereEq("id", created.ID).Update(ctx, map[string]any{"sections": db.NewJSON(sections)}); err != nil {
		t.Fatal(err)
	}
	editor, author := tests.AsUser(client, member), tests.AsUser(client.NewBrowser(), writer)
	view := "/picks/rundowns/" + strconv.FormatInt(created.ID, 10)
	options := "/picks/rundowns/fields/sections.pick.lead_id/options"

	// The edit page labels each block's lead with its type, since a post and
	// a meetup may share a key.
	want := map[string]any{"sections.pick.lead_id": []any{
		leadOption("meetup", meetup.ID, "Rust Hanoi #12"),
		leadOption("post", post.ID, "Ownership in practice"),
	}}
	if got := editor.Get(view + "/edit").AssertOK().Prop[map[string]any]("optionLabels"); !reflect.DeepEqual(got, want) {
		t.Errorf("the edit page labels %v, not %v", got, want)
	}

	// A block searches the records of the type that it holds, in that type's
	// resource's scope and policy.
	editor.GetJSON(options + "?parent=meetup&search=Rust+Hanoi").AssertOK().AssertExactJSON([]map[string]any{
		{"value": strconv.FormatInt(meetup.ID, 10), "label": "Rust Hanoi #12"},
	})
	author.GetJSON(options + "?parent=post&search=Ownership").AssertOK().AssertExactJSON([]map[string]any{
		{"value": strconv.FormatInt(post.ID, 10), "label": "Ownership in practice"},
	})
	author.GetJSON(options + "?parent=meetup").AssertForbidden()

	// A save checks each block's type and key as one choice.
	save := func(user *webtest.Client, sections ...rundownSection) *webtest.Response {
		return user.WithoutRedirects().From(view+"/edit").WithHeader("If-Match", "*").PatchJSON(view, map[string]any{"sections": sections})
	}
	save(editor, picked("post", post.ID), picked("meetup", calledOff.ID)).
		AssertUnprocessable().
		AssertInvalidMessage("sections.1.data.lead_id", "The selected lead is invalid.")
	saigon := models.Meetup{Title: "Rust Saigon #3", StartsAt: meetup.StartsAt}
	if err := model.Create(ctx, &saigon); err != nil {
		t.Fatal(err)
	}
	save(author, picked("meetup", saigon.ID)).AssertUnprocessable().AssertInvalid("sections.0.data.lead_id")
	save(editor, picked("video", meetup.ID)).AssertUnprocessable().AssertInvalid("sections.0.data.lead_type")

	save(editor, picked("post", post.ID), picked("meetup", meetup.ID)).AssertRedirect(view + "/edit")
	saved, err := model.Query[rundown]().WhereEq("id", created.ID).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if got, want := marshalled(t, saved.Sections.V), marshalled(t, []rundownSection{picked("post", post.ID), picked("meetup", meetup.ID)}); got != want {
		t.Errorf("the sections are %s, not %s", got, want)
	}

	// A block keeps the lead that the issue holds, which its type no longer
	// offers.
	if _, err := model.Query[models.Meetup]().WhereEq("id", meetup.ID).Update(ctx, map[string]any{"cancelled_at": time.Now().UTC()}); err != nil {
		t.Fatal(err)
	}
	save(editor, picked("meetup", meetup.ID), picked("post", post.ID)).AssertRedirect(view + "/edit")
}

func TestEachRelatedRecordPicksItsLeadAmongTheRecordsOfItsOwnType(t *testing.T) {
	client := picks(t)
	ctx := client.Context()
	member := tests.Hire(t, ctx, models.RoleEditor, "picks@forge.test")
	title := models.Publication{Name: "The Kiln", Slug: "kiln"}
	if err := model.Create(ctx, &title); err != nil {
		t.Fatal(err)
	}
	post, meetup, calledOff := pickedLeads(t, ctx, title.ID, member.ID)
	first := models.Issue{PublicationID: title.ID, Number: 1, Subject: "Ownership", LeadType: new("post"), LeadID: &post.ID, Sections: db.NewJSON([]models.IssueSection{})}
	second := models.Issue{PublicationID: title.ID, Number: 2, Subject: "Meetups", Sections: db.NewJSON([]models.IssueSection{})}
	if err := errors.Join(model.Create(ctx, &first), model.Create(ctx, &second)); err != nil {
		t.Fatal(err)
	}
	editor := tests.AsUser(client, member)
	view := "/picks/lineups/" + strconv.FormatInt(title.ID, 10)

	want := map[string]any{"issues.lead_id": []any{leadOption("post", post.ID, "Ownership in practice")}}
	if got := editor.Get(view + "/edit").AssertOK().Prop[map[string]any]("optionLabels"); !reflect.DeepEqual(got, want) {
		t.Errorf("the edit page labels %v, not %v", got, want)
	}
	editor.GetJSON("/picks/lineups/fields/issues.lead_id/options?parent=meetup&search=Rust+Hanoi").AssertOK().AssertExactJSON([]map[string]any{
		{"value": strconv.FormatInt(meetup.ID, 10), "label": "Rust Hanoi #12"},
	})

	issue := func(issue models.Issue, kind string, key int64) map[string]any {
		return map[string]any{"id": issue.ID, "number": issue.Number, "subject": issue.Subject, "lead_type": kind, "lead_id": key}
	}
	save := func(issues ...map[string]any) *webtest.Response {
		return editor.WithoutRedirects().From(view+"/edit").WithHeader("If-Match", "*").PatchJSON(view, map[string]any{"issues": issues})
	}
	save(issue(first, "post", post.ID), issue(second, "meetup", calledOff.ID)).AssertUnprocessable().AssertInvalid("issues.1.lead_id")

	save(issue(first, "post", post.ID), issue(second, "meetup", meetup.ID)).AssertRedirect(view + "/edit")
	led, err := model.Query[models.Issue]().WhereEq("id", second.ID).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if led.LeadType == nil || *led.LeadType != "meetup" || led.LeadID == nil || *led.LeadID != meetup.ID {
		t.Errorf("the second issue leads with %v %v", led.LeadType, led.LeadID)
	}
}
