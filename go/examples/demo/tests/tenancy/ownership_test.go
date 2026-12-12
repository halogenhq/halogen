package tenancy

import (
	"fmt"
	"slices"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen/activitylog"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// What a title owns, as the staff's writes under it see: a post or a reader
// is the title's whatever the request names, a reader may subscribe to each
// title once, a post files under its own title's sections alone, and the
// reindex that a save queues knows the title it ran under.

func TestAPostWrittenUnderTheForgeIsTheForgesWhateverTheRequestNames(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, anvil := title(t, ctx, "forge"), title(t, ctx, "anvil")
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")

	editor.From("/admin/forge/posts/create").WithoutRedirects().
		PostJSON("/admin/forge/posts", map[string]any{"title": "Async closures in practice", "publication_id": anvil.ID}).
		AssertFound()
	post, err := model.Query[models.Post]().WhereEq("title", "Async closures in practice").First(ctx)
	if err != nil || post.PublicationID != forge.ID {
		t.Fatalf("the post is The Anvil's (%d), %v", post.PublicationID, err)
	}
}

func TestAReaderSubscribesToEachTitleOnce(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, anvil := title(t, ctx, "forge"), title(t, ctx, "anvil")
	moderator := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "moderator")
	create(t, ctx, &models.Subscriber{PublicationID: anvil.ID, Email: "a@example.com", FirstName: "An"})
	// A request that names The Anvil still adds the reader to The Forge.
	store := func() map[string]any {
		return map[string]any{"email": "a@example.com", "first_name": "An", "status": models.SubscriberStatusSubscribed, "publication_id": anvil.ID}
	}

	// The Anvil's reader may read The Forge too, once.
	moderator.From("/admin/forge/subscribers").WithoutRedirects().PostJSON("/admin/forge/subscribers", store()).AssertFound()
	moderator.WithHeader("Accept", "application/json").PostJSON("/admin/forge/subscribers", store()).AssertUnprocessable().AssertInvalid("email")
	readers, err := model.Query[models.Subscriber]().WhereEq("email", "a@example.com").OrderBy("publication_id").Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	var titles []int64
	for _, reader := range readers {
		titles = append(titles, reader.PublicationID)
	}
	want := []int64{forge.ID, anvil.ID}
	slices.Sort(want)
	if !slices.Equal(titles, want) {
		t.Errorf("the reader reads the titles %v, want %v", titles, want)
	}
}

func TestAPostFilesUnderItsOwnTitlesSectionsAlone(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, anvil := title(t, ctx, "forge"), title(t, ctx, "anvil")
	ours := create(t, ctx, &models.Category{PublicationID: forge.ID, Name: "Compilers", Slug: "compilers"})
	theirs := create(t, ctx, &models.Category{PublicationID: anvil.ID, Name: "Microcontrollers", Slug: "microcontrollers"})
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")

	options := editor.GetJSON("/admin/forge/posts/fields/category_id/options?search=o").AssertOK().JSON[[]schema.SelectOption]()
	for _, option := range options {
		if option.Value == fmt.Sprint(theirs.ID) {
			t.Errorf("The Forge's post form offers The Anvil's section %s", option.Label)
		}
	}
	if !slices.ContainsFunc(options, func(option schema.SelectOption) bool { return option.Value == fmt.Sprint(ours.ID) }) {
		t.Errorf("The Forge's post form doesn't offer its own section: %+v", options)
	}

	count := func() int64 {
		n, err := model.Query[models.Post]().WhereEq("title", "Embassy on the RP2350").Count(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return int64(n)
	}
	store := func(category int64) map[string]any {
		return map[string]any{"title": "Embassy on the RP2350", "category_id": category}
	}
	editor.WithHeader("Accept", "application/json").PostJSON("/admin/forge/posts", store(theirs.ID)).AssertUnprocessable().AssertInvalid("category_id")
	if count() != 0 {
		t.Fatal("a post filed under The Anvil's section")
	}
	editor.From("/admin/forge/posts/create").WithoutRedirects().PostJSON("/admin/forge/posts", store(ours.ID)).AssertFound()
	if count() != 1 {
		t.Fatal("the post under The Forge's section isn't saved")
	}
}

// reindexed saves a post of The Forge as its editor, with save, which
// returns the post.
func reindexed(t *testing.T, client *laraveltest.Client) (*models.Publication, *models.Post, func(title string)) {
	t.Helper()
	ctx := client.Context()
	forge := title(t, ctx, "forge")
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	post := create(t, ctx, &models.Post{PublicationID: forge.ID, UserID: staff(t, client, models.RoleEditor).ID, Title: "Async closures in practice", Slug: "async-closures-in-practice"})
	path := fmt.Sprintf("/admin/forge/posts/%d", post.ID)

	return forge, post, func(title string) {
		editor.From(path+"/edit").WithoutRedirects().PatchJSON(path, map[string]any{"title": title}).AssertFound()
	}
}

func TestTheReindexThatASaveQueuesCarriesThePostAlone(t *testing.T) {
	client := tests.New(t)
	queue := queuetest.New(client)
	_, post, save := reindexed(t, client)

	// The title comes with the request's context, which the queued job
	// carries.
	save("Async closures, in practice")
	halogentest.AssertActivityQueued(t, queue, func(j admin.ReindexPost) bool { return j.PostID == post.ID })
}

func TestTheReindexThatASaveRunsKnowsItsTitle(t *testing.T) {
	client := tests.New(t)
	forge, post, save := reindexed(t, client)

	// As the queue runs it, the reindex reads the title with tenancy.Key
	// and notes it in the log.
	save("Async closures in practice")
	halogentest.AssertActivityLogged(t, client.Context(), admin.Activity, "/admin", "posts", post.ID, func(e activitylog.Entry) bool {
		return e.Event == "reindexed" && e.Tenant != nil && *e.Tenant == fmt.Sprint(forge.ID)
	})
}
