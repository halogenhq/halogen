package console

import (
	"context"
	"errors"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/collaboration"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// A drafts store whose prune fails, as a table that a migration is changing would.
type lockedDrafts struct{}

func (lockedDrafts) Find(context.Context, collaboration.Document) (*collaboration.Draft, error) {
	return nil, nil
}

func (lockedDrafts) Create(context.Context, collaboration.Document, []byte) (bool, error) {
	return false, nil
}

func (lockedDrafts) Replace(context.Context, collaboration.Document, int64, []byte) (bool, error) {
	return false, nil
}

func (lockedDrafts) Prune(context.Context, string, time.Time) (int64, error) {
	return 0, errors.New("the drafts' table is locked")
}

func (lockedDrafts) HasTable(context.Context) (bool, error) { return true, nil }

func TestPruneReportsAStoreThatFailsAndPrunesTheRest(t *testing.T) {
	allow := func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }
	admin := halogen.NewPanel[operator]("admin", allow).Renderer(halogentest.NewFixtureRenderer()).
		FilesDisk("local").CollaborationDrafts(lockedDrafts{})
	archive := halogen.NewPanel[operator]("archive", allow).Renderer(halogentest.NewFixtureRenderer()).
		FilesDisk("public").AllowPublicFilesDisk()
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{New[operator](), admin, archive}},
		laraveltest.FakeDisk("local", "public"))
	ctx := client.Context()
	for _, disk := range []string{"local", "public"} {
		if err := client.Disk(disk).Put(ctx, "halogen-tmp/7/photo.jpg", []byte("jpeg")); err != nil {
			t.Fatal(err)
		}
	}

	client.Travel(2 * 24 * time.Hour)
	client.Command("halogen:prune").AssertExitCode(1).
		AssertErrorOutputContains("The admin panel: the drafts' table is locked").
		AssertErrorOutputContains("Deleted 2 stale files, and left what failed above.")
	// The admin panel's failure leaves the archive's prune to run.
	client.Disk("local").AssertMissing("halogen-tmp/7/photo.jpg")
	client.Disk("public").AssertMissing("halogen-tmp/7/photo.jpg")
}

// A plugin that keeps the deliveries of a webhook.
type deliveriesPlugin struct{ err error }

func (deliveriesPlugin) ID() string  { return "deliveries" }
func (deliveriesPlugin) Schema() int { return schema.VersionNumber }
func (p deliveriesPlugin) Register(panel *halogen.Panel[operator]) {
	panel.OnPrune("webhook deliveries", func(context.Context) (int64, error) { return 3, p.err })
}

func TestPruneRunsThePartOfAPluginAndTheRestWhenOneFails(t *testing.T) {
	allow := func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }
	admin := halogen.NewPanel[operator]("admin", allow).Renderer(halogentest.NewFixtureRenderer()).
		Plugins(deliveriesPlugin{err: errors.New("the table is locked")})
	archive := halogen.NewPanel[operator]("archive", allow).Renderer(halogentest.NewFixtureRenderer()).
		Plugins(deliveriesPlugin{})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{New[operator](), admin, archive}},
		laraveltest.FakeDisk("local"))

	client.Command("halogen:prune").AssertExitCode(1).
		AssertErrorOutputContains("The admin panel: the webhook deliveries couldn't be deleted: the table is locked").
		AssertErrorOutputContains("Deleted 3 webhook deliveries of the archive panel.")
	if _, err := admin.Prune(client.Context()); err == nil {
		t.Error("the panel's own prune leaves out the plugin's part")
	}
}
