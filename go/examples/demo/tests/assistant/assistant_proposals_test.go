package assistant_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

var panels = halogen.For[models.User]()

type Policy[M any] = halogen.Policy[M, models.User]

type deskInput struct {
	NotifyWriter bool   `json:"notify_writer"`
	Note         string `json:"note"`
}

func deskPosts() *halogen.Resource[models.Post, models.User] {
	return panels.NewResource[models.Post]().
		Policy(Policy[models.Post]{
			ViewAny: policies.ViewAnyPosts, View: policies.ViewPost, Create: policies.CreatePost, Update: policies.UpdatePost, Delete: policies.DeletePost,
		}).
		AI(func(*models.Post) *ai.Access { return ai.NewReadAccess().Create().Update() }).
		FormWithExtra(func(p *models.Post, in *deskInput) *form.Form {
			return form.New(
				form.NewHidden(&p.UserID).FillOnCreateFunc(func(ctx context.Context) (int64, error) { return auth.User[models.User](ctx).ID, nil }),
				form.NewHidden(&p.PublicationID).FillOnCreateFunc(func(context.Context) (int64, error) { return 1, nil }),
				form.NewTextInput(&p.Title).Required(),
				form.NewBelongsToManySelect(&p.Tags, func(t *models.Tag) *string { return &t.Name }),
				form.NewToggle(&in.NotifyWriter).Label("Notify the writer"),
				form.NewTextInput(&in.Note).VisibleFor(policies.ViewFee),
			)
		}).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
}

func deskStaff() *halogen.Resource[models.User, models.User] {
	return panels.NewResource[models.User]().Slug("staff").
		RecordTitleAttribute(func(u *models.User) *string { return &u.Name }).
		Policy(Policy[models.User]{
			ViewAny: policies.ViewAnyStaff, View: policies.ViewStaffMember, Create: policies.InviteStaff, Update: policies.UpdateStaffMember, Delete: policies.DeleteStaffMember,
		}).
		AI(func(u *models.User) *ai.Access { return ai.NewReadAccess().Update().RelationManager(&u.Categories) }).
		Form(func(u *models.User) *form.Form { return form.New(form.NewTextInput(&u.Name).Required()) }).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) }).
		RelationManagers(panels.NewRelationManager(func(u *models.User) *[]models.Category { return &u.Categories }).
			Title("Beats").
			RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
			Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }).
			JoinRowForm(func(b *models.Beat) *form.Form {
				return form.New(form.NewToggle(&b.LeadEditor).Label("Lead editor"), form.NewDatePicker(&b.Since))
			}).
			HeaderActions(action.NewAttachAction()).
			ToolbarActions(action.NewDetachBulkAction()))
}

func desk(t *testing.T, resources ...halogen.PanelResource[models.User]) *laraveltest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	resources = append(resources,
		panels.NewResource[models.Tag]().
			Policy(Policy[models.Tag]{ViewAny: policies.ViewAnyTags, Create: policies.CreateTag, Update: policies.UpdateTag, Delete: policies.DeleteTag}).
			Form(func(tag *models.Tag) *form.Form { return form.New(form.NewTextInput(&tag.Name).Required()) }).
			Table(func(tag *models.Tag) *table.Table { return table.New(table.NewTextColumn(&tag.Name)) }),
		panels.NewResource[models.Category]().
			RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
			Policy(Policy[models.Category]{ViewAny: policies.ViewAnyCategories, View: policies.ViewCategory, Create: policies.CreateCategory, Update: policies.UpdateCategory, Delete: policies.DeleteCategory}).
			Form(func(c *models.Category) *form.Form { return form.New(form.NewTextInput(&c.Name).Required()) }).
			Table(func(c *models.Category) *table.Table { return table.New(table.NewTextColumn(&c.Name)) }))

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, halogen.NewPanel("desk", policies.ViewPanel).
			Renderer(renderer).
			AccessTokens(admin.AccessTokens).
			Conversations(admin.Conversations).
			Assistant(assistant.New()).
			MCP(mcp.New()).
			Resources(resources...))
	}))
}

// asksFor is the card of the one write that the assistant asks editor for.
func asksFor(t *testing.T, client *laraveltest.Client, user *models.User, tool string, arguments map[string]any) schema.Proposal {
	t.Helper()
	halogentest.FakeAssistant(t, client).Script(halogentest.CallReply(tool, arguments))
	asked := halogentest.NewAssistant(t, client, "/desk", user).Send("Do it").AssertStatus(schema.MessageStatusAwaitingApproval)

	return cardOf(t, asked)
}

func cardOf(t *testing.T, asked *halogentest.AssistantAnswer) schema.Proposal {
	t.Helper()
	for _, part := range asked.Message.Parts {
		if part.Tool != nil && part.Tool.Approval != nil && part.Tool.Approval.Approved == nil && part.Tool.Approval.Descriptor != nil {
			return *part.Tool.Approval.Descriptor
		}
	}
	parts, _ := json.Marshal(asked.Message.Parts)
	t.Fatalf("the assistant asked for nothing: %s", parts)

	return schema.Proposal{}
}

func versionOf(t *testing.T, client *laraveltest.Client, user *models.User, resource string, key int64) jsontext.Value {
	t.Helper()

	return halogentest.NewMCP(t, client, "desk", "/desk/mcp", user).Tool("get-record", map[string]any{"resource": resource, "key": key}).AssertOK().
		Structured[struct {
		Version jsontext.Value `json:"version"`
	}]().Version
}

func TestAnApprovedAttachAndDetachChangeTheSectionThatTheCardNames(t *testing.T) {
	client := desk(t, deskPosts(), deskStaff())
	ctx := client.Context()
	owner, manager := tests.Staff(t, ctx, models.RoleAuthor), tests.Staff(t, ctx, models.RoleAdmin)
	category := client.Find[models.Category](1)
	beat := func() *db.Query {
		return db.Table("category_user").WhereEq("user_id", owner.ID).WhereEq("category_id", category.ID)
	}
	if _, err := beat().Delete(ctx); err != nil {
		t.Fatal(err)
	}
	change := func(action string, key any) map[string]any {
		return map[string]any{"resource": "staff", "relationship": "categories", "record": owner.ID, "action": action, "keys": []any{key}}
	}
	attach := change("attach", category.ID)
	attach["input"] = map[string]any{"lead_editor": true}
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", attach),
		halogentest.TextReply("Added"),
		halogentest.CallReply("run-action", change("detach", category.Slug)),
		halogentest.TextReply("Removed"),
	)
	conversation := halogentest.NewAssistant(t, client, "/desk", manager)

	asked := conversation.Send("Give them the section")
	card := cardOf(t, asked)
	if want := "Add existing “" + category.Name + "” (User “" + owner.Name + "”, Beats)"; card.Summary != want {
		t.Errorf("the card says %q, not %q", card.Summary, want)
	}
	if len(card.Records) != 1 || card.Count != nil || card.Records[0].Title != category.Name || card.Records[0].URL == nil || !strings.HasSuffix(*card.Records[0].URL, "/categories/"+category.Slug+"/edit") {
		t.Errorf("the card counts %v of the records %+v", card.Count, card.Records)
	}
	if len(card.Input) != 1 || card.Input[0].Field != "lead_editor" || card.Input[0].Label != "Lead editor" || string(card.Input[0].Value) != "true" {
		t.Errorf("the card shows the join row %+v", card.Input)
	}
	conversation.Approve(asked)
	if links, err := beat().WhereEq("lead_editor", true).Count(ctx); err != nil || links != 1 {
		t.Errorf("the approval linked %d sections: %v", links, err)
	}

	asked = conversation.Send("Take it back")
	if card, want := cardOf(t, asked), "Remove “"+category.Name+"” (User “"+owner.Name+"”, Beats)"; card.Summary != want {
		t.Errorf("the card says %q, not %q", card.Summary, want)
	}
	conversation.Approve(asked)
	if links, err := beat().Count(ctx); err != nil || links != 0 {
		t.Errorf("the approval left %d links: %v", links, err)
	}
}

func TestAnAttachAnswersThePageOfTheRecordThatItsKeyNames(t *testing.T) {
	client := desk(t, deskPosts(), deskStaff())
	ctx := client.Context()
	owner, manager := tests.Staff(t, ctx, models.RoleAuthor), tests.Staff(t, ctx, models.RoleAdmin)
	category := client.Find[models.Category](1)
	if _, err := db.Table("category_user").WhereEq("user_id", owner.ID).WhereEq("category_id", category.ID).Delete(ctx); err != nil {
		t.Fatal(err)
	}

	// The attach takes the section's id, and its page's URL names its slug.
	ran := halogentest.NewMCP(t, client, "desk", "/desk/mcp", manager).Scopes(ai.ScopeRead, ai.ScopeWrite).Tool("run-action", map[string]any{
		"resource": "staff", "relationship": "categories", "record": owner.ID, "action": "attach", "keys": []int64{category.ID},
	}).AssertOK().Structured[struct {
		Outcomes []struct {
			Key string  `json:"key"`
			URL *string `json:"url"`
		} `json:"outcomes"`
	}]()
	if len(ran.Outcomes) != 1 || ran.Outcomes[0].Key != strconv.FormatInt(category.ID, 10) {
		t.Fatalf("the attach answers %+v", ran.Outcomes)
	}
	if location := ran.Outcomes[0].URL; location == nil || !strings.HasSuffix(*location, "/categories/"+category.Slug+"/edit") {
		t.Errorf("the attach answers no page of %q: %v", category.Slug, location)
	}
}

func TestASavesCardShowsItsRelatedValuesAndItsExtraInput(t *testing.T) {
	client := desk(t, deskPosts())
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	post := models.Post{PublicationID: 1, UserID: editor.ID, Title: "Zig at work", Stage: models.StageDraft}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}

	card := asksFor(t, client, editor, "update-record", map[string]any{
		"resource": "posts", "key": post.ID, "version": versionOf(t, client, editor, "posts", post.ID),
		"values": map[string]any{"tags": []string{"1", "2"}, "notify_writer": true},
	})

	assertCard(t, card, `["1","2"]`)
	if links, err := db.Table("post_tag").WhereEq("post_id", post.ID).Count(ctx); err != nil || links != 0 {
		t.Errorf("the card linked %d tags: %v", links, err)
	}
}

func TestACreatesCardShowsItsRelatedValuesAndItsExtraInput(t *testing.T) {
	for name, posts := range map[string]*halogen.Resource[models.Post, models.User]{
		"the resource's create": deskPosts(),
		"the host's create": deskPosts().CreateRecordFunc(func(context.Context, *models.Post) (*models.Post, error) {
			t.Error("the card ran the host's create")
			return nil, nil
		}),
	} {
		t.Run(name, func(t *testing.T) {
			client := desk(t, posts)
			ctx := client.Context()
			before, err := db.Table("posts").Count(ctx)
			if err != nil {
				t.Fatal(err)
			}

			card := asksFor(t, client, tests.Staff(t, ctx, models.RoleEditor), "create-record", map[string]any{
				"resource": "posts", "values": map[string]any{"title": "Zig at work", "tags": []string{"1", "2"}, "notify_writer": true},
			})

			assertCard(t, card, `["1","2"]`)
			if after, err := db.Table("posts").Count(ctx); err != nil || after != before {
				t.Errorf("the card left %d posts of %d: %v", after, before, err)
			}
		})
	}
}

func assertCard(t *testing.T, card schema.Proposal, tags string) {
	t.Helper()
	at := slices.IndexFunc(card.Changes, func(change schema.ActivityChange) bool { return change.Field == "tags" })
	if at < 0 || string(card.Changes[at].New) != tags {
		encoded, _ := json.Marshal(card.Changes)
		t.Errorf("the card shows the changes %s", encoded)
	}
	if len(card.Input) != 1 || card.Input[0].Field != "notify_writer" || card.Input[0].Label != "Notify the writer" || string(card.Input[0].Value) != "true" {
		t.Errorf("the card shows the input %+v", card.Input)
	}
}

// The hook ends the preview's transaction itself, so that its rollback fails.
func TestACardWhosePreviewCantRollBackIsAnError(t *testing.T) {
	meetups := panels.NewResource[models.Meetup]().
		Policy(Policy[models.Meetup]{ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup}).
		AI(func(*models.Meetup) *ai.Access { return ai.NewReadAccess().Create() }).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(
				form.NewTextInput(&m.Title).Required(),
				form.NewHidden(&m.StartsAt).FillOnCreateFunc(func(context.Context) (time.Time, error) { return time.Now(), nil }),
				form.NewHasManyRepeater(&m.AgendaItems).
					Schema(func(a *models.AgendaItem) []form.Component {
						return []form.Component{form.NewTextInput(&a.Title).Required(), form.NewTimePicker(&a.StartsAt).Required()}
					}).
					AfterCreate(func(ctx context.Context, _ *models.AgendaItem) error {
						_, err := db.Exec(ctx, "rollback")
						return err
					}))
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	agenda := panels.NewResource[models.AgendaItem]().WithoutCreatePage().
		Policy(Policy[models.AgendaItem]{ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: func(*models.AgendaItem) auth.Ability[models.User] { return policies.CreateMeetup() }, Delete: func(*models.AgendaItem) auth.Ability[models.User] { return policies.CreateMeetup() }}).
		Table(func(a *models.AgendaItem) *table.Table { return table.New(table.NewTextColumn(&a.Title)) })
	client := desk(t, meetups, agenda)
	if db.From(client.Context()).Dialect() != db.SQLite {
		t.Skip("the other engines roll back a transaction that has ended")
	}
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("create-record", map[string]any{"resource": "meetups", "values": map[string]any{
			"title": "Rust Hanoi", "agenda_items": []any{map[string]any{"title": "Doors", "starts_at": "18:30:00"}},
		}}),
		halogentest.TextReply("It failed."),
	)

	halogentest.NewAssistant(t, client, "/desk", tests.Staff(t, client.Context(), models.RoleAdmin)).Send("Plan it").
		AssertNothingProposed().
		AssertToolError("create-record", "The tool failed.")
}

// The staff may delete a draft that they don't view, and read no post's timeline.
func TestADeletesCardNamesOnlyAViewedRecordAndLinksToItWhoeverReadsItsTimeline(t *testing.T) {
	client := desk(t, panels.NewResource[models.Post]().
		RecordTitleAttribute(func(p *models.Post) *string { return &p.Title }).
		Policy(Policy[models.Post]{
			ViewAny: policies.ViewAnyPosts, Create: policies.CreatePost, Update: policies.UpdatePost,
			View: func(post *models.Post) auth.Ability[models.User] {
				return func(context.Context, *models.User) error { return auth.Allow(post.Published) }
			},
			Delete: func(*models.Post) auth.Ability[models.User] {
				return func(context.Context, *models.User) error { return nil }
			},
			ViewActivity: func(*models.Post) auth.Ability[models.User] {
				return func(context.Context, *models.User) error { return auth.Deny("The timeline is the desk's.") }
			},
		}).
		AI(func(*models.Post) *ai.Access { return ai.NewReadAccess().Delete() }).
		Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Slug)) }))
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	for _, published := range []bool{true, false} {
		post, err := model.Query[models.Post]().WhereEq("published", published).First(ctx)
		if err != nil {
			t.Fatal(err)
		}
		card := asksFor(t, client, editor, "delete-record", map[string]any{"resource": "posts", "key": post.ID})
		if len(card.Records) != 1 {
			t.Fatalf("the card shows %+v", card.Records)
		}
		record := card.Records[0]
		if names := strings.Contains(card.Summary, post.Title) && record.Title == post.Title; names != published {
			t.Errorf("published %t: the card says %q of %q", published, card.Summary, record.Title)
		}
		if strings.Contains(card.Summary, post.Title) != published || (record.URL != nil) != published {
			t.Errorf("published %t: the card links to %v and says %q", published, record.URL, card.Summary)
		}
	}
}
