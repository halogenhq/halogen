package events

import (
	"context"
	"strconv"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	tags "github.com/halogenhq/halogen-tags/go"
	spatie "github.com/spatie/laravel-tags-go"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

func TestAMeetupIsDuplicatedAsNextMonthsThroughItsForm(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	startsAt := time.Date(2027, time.March, 4, 11, 0, 0, 0, time.UTC)
	endsAt := startsAt.Add(2 * time.Hour)
	march := models.Meetup{Title: "Rust Hanoi monthly", StartsAt: startsAt, EndsAt: &endsAt, Languages: db.NewJSON([]string{"vi"}), Slides: db.JSON[[]string]{V: []string{"slides/march.pdf"}},
		Speakers: db.NewJSON([]models.Speaker{{Name: "Lan", Topic: "Borrowing", Minutes: 30, Headshot: new("speakers/lan.png")}}),
		Description: new(db.NewJSON(map[string]any{"type": "doc", "content": []any{
			map[string]any{"type": "paragraph", "content": []any{map[string]any{"type": "text", "text": "Every month"}}},
			map[string]any{"type": "image", "attrs": map[string]any{"id": "meetups/poster.png", "src": "/storage/meetups/poster.png"}},
		}}))}
	if err := model.Create(ctx, &march); err != nil {
		t.Fatal(err)
	}
	key := strconv.FormatInt(march.ID, 10)
	moderator := tests.As(t, client, models.RoleModerator)

	list := moderator.Get("/admin/forge/meetups?per_page=100").AssertOK()
	halogentest.ReadList(t, list).AssertRecordActionVisible(key, "replicate")
	halogentest.AssertActionHasLabel(t, list, "replicate", "Nhân bản thành buổi gặp mặt tháng sau")

	halogentest.CallAction(moderator.WithoutRedirects(), "/admin/forge/meetups/"+key, "replicate", nil).AssertFound()
	april, err := model.Query[models.Meetup]().WhereEq("title", "Rust Hanoi monthly").Where("id", "!=", march.ID).First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if !april.StartsAt.Equal(startsAt.AddDate(0, 1, 0)) || april.EndsAt == nil || !april.EndsAt.Equal(endsAt.AddDate(0, 1, 0)) || len(april.Slides.V) != 0 {
		t.Errorf("the copy is %+v", april)
	}
	if speakers := april.Speakers.V; len(speakers) != 1 || speakers[0].Name != "Lan" || speakers[0].Headshot != nil {
		t.Errorf("the copy's speakers are %+v", speakers)
	}
	if content, _ := april.Description.V["content"].([]any); len(content) != 1 {
		t.Errorf("the copy's description is %+v", april.Description.V)
	}
	if kept := client.Find[models.Meetup](march.ID); len(kept.Slides.V) != 1 || kept.Speakers.V[0].Headshot == nil {
		t.Errorf("this month's files moved: %+v", kept)
	}

	// The policy's create decides: a viewer, who creates no meetup, isn't
	// offered a copy.
	viewer := tests.As(t, client, models.RoleViewer)
	halogentest.ReadList(t, viewer.Get("/admin/forge/meetups?per_page=100").AssertOK()).AssertRecordActionHidden(key, "replicate")
	halogentest.CallAction(viewer, "/admin/forge/meetups/"+key, "replicate", nil).AssertForbidden()
}

// A panel of these tests' own at /reruns, whose authors create a meetup and
// read none, and which shows the topics to the editors alone. The policy of
// repeats declares no Replicate.
func reruns(t *testing.T) *laraveltest.Client {
	t.Helper()
	allow := func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }
	resource := func(slug, owner string, replicate func(*models.Meetup) auth.Ability[models.User]) *halogen.Resource[models.Meetup, models.User] {
		return halogen.For[models.User]().NewResource[models.Meetup]().Slug(slug).
			Policy(halogen.Policy[models.Meetup, models.User]{
				Owner:   owner,
				ViewAny: allow,
				View: func(*models.Meetup) auth.Ability[models.User] {
					return func(_ context.Context, user *models.User) error { return auth.Allow(user.Role != models.RoleAuthor) }
				},
				Create:    allow,
				Update:    func(*models.Meetup) auth.Ability[models.User] { return allow() },
				Delete:    func(*models.Meetup) auth.Ability[models.User] { return allow() },
				Replicate: replicate,
			}).
			Form(func(m *models.Meetup) *form.Form {
				return form.New(
					form.NewTextInput(&m.Title).Required(),
					form.NewDateTimePicker(&m.StartsAt).Required(),
					tags.OfType[models.Meetup]("topic").Input(&m.Topics).VisibleFor(policies.CreateTopics),
				)
			}).
			Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) }).
			RecordActions(action.NewReplicateAction())
	}
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("reruns", policies.ViewPanel).Renderer(renderer).Resources(
		resource("reruns", "RerunPolicy", policies.ReplicateMeetup),
		resource("repeats", "RepeatPolicy", nil),
	).Plugins(tags.New[models.User]())
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
}

func TestACopyNeedsThePolicysViewCreateAndReplicate(t *testing.T) {
	client := reruns(t)
	ctx := client.Context()
	now := time.Now()
	held := models.Meetup{Title: "Rust Hanoi", StartsAt: now.AddDate(0, 0, 7)}
	calledOff := models.Meetup{Title: "Go Hanoi", StartsAt: now.AddDate(0, 0, 7), CancelledAt: &now}
	for _, meetup := range []*models.Meetup{&held, &calledOff} {
		if err := model.Create(ctx, meetup); err != nil {
			t.Fatal(err)
		}
	}
	for _, copies := range []struct {
		role    models.Role
		slug    string
		meetup  models.Meetup
		allowed bool
	}{
		{models.RoleEditor, "reruns", held, true},
		{models.RoleEditor, "reruns", calledOff, false},
		{models.RoleEditor, "repeats", calledOff, true},
		// The policy's Create and Replicate allow the author, who doesn't
		// read the meetup.
		{models.RoleAuthor, "reruns", held, false},
		{models.RoleAuthor, "repeats", held, false},
	} {
		user := tests.As(t, client, copies.role).WithoutRedirects()
		list := halogentest.ReadList(t, user.Get("/reruns/"+copies.slug+"?per_page=100").AssertOK())
		answer := halogentest.CallAction(user, "/reruns/"+copies.slug+"/"+itoa(copies.meetup.ID), "replicate", nil)
		if copies.allowed {
			list.AssertRecordActionVisible(copies.meetup.ID, "replicate")
			answer.AssertFound()
		} else {
			list.AssertRecordActionHidden(copies.meetup.ID, "replicate")
			answer.AssertForbidden()
		}
	}
}

func TestACopyLeavesOutARelatedValueThatItsUserDoesntSee(t *testing.T) {
	client := reruns(t)
	ctx := client.Context()
	topic := spatie.Selection{Type: new("topic")}
	rust, err := spatie.From(ctx).Find(ctx, "Rust", topic)
	if err != nil {
		t.Fatal(err)
	}
	source := models.Meetup{Title: "Rust Hanoi", StartsAt: time.Now().AddDate(0, 0, 7)}
	if err := model.Create(ctx, &source); err != nil {
		t.Fatal(err)
	}
	if err := spatie.Attach(ctx, &source, []spatie.Ref{{ID: rust.ID}}, topic); err != nil {
		t.Fatal(err)
	}
	for _, copies := range []struct {
		role   models.Role
		topics int
	}{{models.RoleModerator, 0}, {models.RoleEditor, 1}} {
		user := tests.As(t, client, copies.role).WithoutRedirects()
		halogentest.CallAction(user, "/reruns/reruns/"+itoa(source.ID), "replicate", nil).AssertFound()
		replica, err := model.Query[models.Meetup]().OrderByDesc("id").First(ctx)
		if err != nil || replica.ID == source.ID {
			t.Fatalf("the copy is %+v: %v", replica, err)
		}
		tagged, err := spatie.For(ctx, &replica)
		if err != nil {
			t.Fatal(err)
		}
		if held, err := tagged.Query(topic).Get(ctx); err != nil || len(held) != copies.topics {
			t.Errorf("the %s's copy carries %+v: %v", copies.role, held, err)
		}
	}
}
