package assistant_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"
	"testing"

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
				form.NewBelongsToManySelect(&p.Tags, "name"),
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
	for _, part := range asked.Message.Parts {
		if part.Tool != nil && part.Tool.Approval != nil {
			return *part.Tool.Approval.Descriptor
		}
	}
	t.Fatal("the assistant asked for nothing")

	return schema.Proposal{}
}

func versionOf(t *testing.T, client *laraveltest.Client, user *models.User, resource string, key int64) jsontext.Value {
	t.Helper()

	return halogentest.NewMCP(t, client, "desk", "/desk/mcp", user).Tool("get-record", map[string]any{"resource": resource, "key": key}).AssertOK().
		Structured[struct {
		Version jsontext.Value `json:"version"`
	}]().Version
}

func TestAnAttachsCardNamesItsOwnerItsRelationAndItsJoinRow(t *testing.T) {
	client := desk(t, deskPosts(), deskStaff())
	ctx := client.Context()
	owner := tests.Staff(t, ctx, models.RoleAuthor)
	category := client.Find[models.Category](1)
	if _, err := db.Table("category_user").WhereEq("user_id", owner.ID).WhereEq("category_id", category.ID).Delete(ctx); err != nil {
		t.Fatal(err)
	}

	card := asksFor(t, client, tests.Staff(t, ctx, models.RoleAdmin), "run-action", map[string]any{
		"resource": "staff", "relationship": "categories", "record": owner.ID, "action": "attach", "keys": []string{category.Slug}, "input": map[string]any{"lead_editor": true},
	})

	if want := "Attach “" + category.Name + "” (User “" + owner.Name + "”, Beats)"; card.Summary != want {
		t.Errorf("the card says %q, not %q", card.Summary, want)
	}
	if len(card.Records) != 1 || card.Count != nil {
		t.Errorf("the card counts %v of the records %+v", card.Count, card.Records)
	}
	if len(card.Input) != 1 || card.Input[0].Field != "lead_editor" || card.Input[0].Label != "Lead editor" || string(card.Input[0].Value) != "true" {
		t.Errorf("the card shows the join row %+v", card.Input)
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
