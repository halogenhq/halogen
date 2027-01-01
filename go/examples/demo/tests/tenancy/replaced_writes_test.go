package tenancy

import (
	"context"
	"strconv"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A fixture panel, the press desk at /press, whose tags save and delete
// through functions of their own. The save gives a tag named "hand over" to
// another title, as a service that writes past the panel could.
func replacingDesk(elsewhere func() int64) *halogen.Panel[models.User] {
	tags := halogen.For[models.User]().NewResource[models.Tag]().
		TenantOwnershipRelationship(func(p *models.Tag) *int64 { return &p.PublicationID }).
		SaveRecordFunc(func(ctx context.Context, tag *models.Tag, values db.Values) error {
			if values["name"] == "hand over" {
				values["publication_id"] = elsewhere()
			}
			values["handle"] = "renamed"
			return model.Update(ctx, tag, values)
		}).
		DeleteRecordFunc(func(ctx context.Context, tag *models.Tag) error {
			return model.Update(ctx, tag, db.Values{"name": "Retired"})
		}).
		Policy(halogen.Policy[models.Tag, models.User]{
			ViewAny: anyone, Create: anyone,
			Update: func(*models.Tag) auth.Ability[models.User] { return anyone() },
			Delete: func(*models.Tag) auth.Ability[models.User] { return anyone() },
		}).
		Form(func(p *models.Tag) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Handle).Required(),
			)
		}).
		Table(func(p *models.Tag) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })

	return halogen.NewPanel("press", policies.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(tags)
}

func TestAReplacedSaveWritesInsideTheTitleAndAReplacedDeleteKeepsTheRow(t *testing.T) {
	var anvil int64
	client := tests.New(t, withPanel(replacingDesk(func() int64 { return anvil })))
	ctx := client.Context()
	anvil = title(t, ctx, "anvil").ID
	tag := create(t, ctx, &models.Tag{PublicationID: title(t, ctx, "forge").ID, Name: "Compilers", Handle: "compilers"})
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	at := "/press/forge/tags/" + strconv.FormatInt(tag.ID, 10)
	stored := func() models.Tag {
		found, err := model.Query[models.Tag]().Find(ctx, tag.ID)
		if err != nil {
			t.Fatal(err)
		}
		return found
	}

	admin.WithHeader("If-Match", "*").PatchJSON(at, map[string]any{"name": "Linkers", "handle": "compilers"}).AssertFound()
	if got := stored(); got.Name != "Linkers" || got.Handle != "renamed" {
		t.Errorf("the replaced save stored %q with the handle %q", got.Name, got.Handle)
	}

	admin.WithHeader("If-Match", "*").PatchJSON(at, map[string]any{"name": "hand over", "handle": "compilers"}).AssertFound()
	if got := stored(); got.Name != "Linkers" || got.PublicationID == anvil {
		t.Errorf("a save that gave the tag to another title stored %q under the title %d", got.Name, got.PublicationID)
	}

	checks := admin.WithPrecognition()
	checks.PatchJSON(at, map[string]any{"name": "Debuggers", "handle": "compilers"}).AssertSuccessfulPrecognition()
	halogentest.CallAction(checks, at, "delete", nil).AssertSuccessfulPrecognition()
	if got := stored(); got.Name != "Linkers" {
		t.Errorf("a Precognition request left the tag named %q", got.Name)
	}

	halogentest.CallAction(admin.From("/press/forge/tags"), at, "delete", nil).AssertFound()
	if got := stored(); got.Name != "Retired" {
		t.Errorf("the replaced delete left the tag named %q", got.Name)
	}
}
