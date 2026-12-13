package stores

import (
	"context"
	"slices"
	"sync"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/tenancy"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The tenant isolation kit over a record store, with a fixture panel, the
// pitch desk at /pitches, whose store keeps each title's pitches to the
// request's tenant: an editor of The Forge reaches no pitch of The Anvil.
// The magazine keeps its pitches nowhere but its posts, so the reference
// app places no store under its titles.

// pitch is a writer's idea for a story, for one title.
type pitch struct {
	Title         string `json:"title"`
	Angle         string `json:"angle"`
	PublicationID int64  `json:"publication_id"`
}

// pitchStore keeps the pitches of every title in memory, and lets each
// request reach its tenant's alone.
type pitchStore struct {
	mu      *sync.Mutex
	pitches *[]pitch
}

// scoped returns the pitches of the request's tenant.
func (s pitchStore) scoped(ctx context.Context) []pitch {
	key, ok := tenancy.Key[int64](ctx)
	s.mu.Lock()
	defer s.mu.Unlock()
	var scoped []pitch
	for _, p := range *s.pitches {
		if ok && p.PublicationID == key {
			scoped = append(scoped, p)
		}
	}

	return scoped
}

func (pitchStore) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"title"}, Searchable: true}
}

func (s pitchStore) Records(ctx context.Context, _ halogen.SourceQuery, _ *models.User) (halogen.SourcePage[pitch], error) {
	rows := s.scoped(ctx)
	total := len(rows)

	return halogen.SourcePage[pitch]{Rows: rows, Total: &total}, nil
}

func (s pitchStore) Find(ctx context.Context, key string, _ *models.User) (*pitch, error) {
	for _, p := range s.scoped(ctx) {
		if p.Title == key {
			return &p, nil
		}
	}

	return nil, nil
}

func (s pitchStore) Update(ctx context.Context, key, _ string, data *halogen.FormData[pitch], user *models.User) (halogen.Stored[pitch], error) {
	found, err := s.Find(ctx, key, user)
	if found == nil || err != nil {
		return halogen.Stored[pitch]{}, err
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	for i := range *s.pitches {
		if (*s.pitches)[i].Title == key && (*s.pitches)[i].PublicationID == found.PublicationID {
			if angle, ok := data.Get(&data.Record().Angle); ok {
				(*s.pitches)[i].Angle = angle
			}
			return halogen.Stored[pitch]{Record: &(*s.pitches)[i]}, nil
		}
	}

	return halogen.Stored[pitch]{}, nil
}

func (s pitchStore) Delete(ctx context.Context, key string, user *models.User) error {
	found, err := s.Find(ctx, key, user)
	if found == nil || err != nil {
		return err
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	*s.pitches = slices.DeleteFunc(*s.pitches, func(p pitch) bool { return p.Title == key && p.PublicationID == found.PublicationID })

	return nil
}

// Stored returns the pitch titled key of any title.
func (s pitchStore) Stored(_ context.Context, key string) (*pitch, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	for _, p := range *s.pitches {
		if p.Title == key {
			return &p, nil
		}
	}

	return nil, nil
}

// StoredCount returns how many pitches every title keeps.
func (s pitchStore) StoredCount(context.Context) (int, error) {
	s.mu.Lock()
	defer s.mu.Unlock()

	return len(*s.pitches), nil
}

// pitchDesk returns the fixture panel over store, with the pitches'
// resource.
func pitchDesk(store pitchStore) (*halogen.Panel[models.User], *halogen.Resource[pitch, models.User]) {
	allowed := func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }
	each := func(*pitch) auth.Ability[models.User] { return allowed() }
	pitches := halogen.NewStoreResource(store, func(p *pitch) *string { return &p.Title }).
		Policy(halogen.Policy[pitch, models.User]{ViewAny: allowed, Create: allowed, Update: each, Delete: each}).
		WithoutCreatePage().
		RecordTitleAttribute(func(p *pitch) *string { return &p.Title }).
		Form(func(p *pitch) *form.Form { return form.New(form.NewTextInput(&p.Angle)) }).
		Table(func(p *pitch) *table.Table { return table.New(table.NewTextColumn(&p.Title).Sortable().Searchable()) })
	panel := halogen.NewPanel("pitches", policies.ViewPanel()).Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(pitches)

	return panel, pitches
}

// withPanel returns an option that adds panel to The Forge.
func withPanel(panel *halogen.Panel[models.User]) laraveltest.Option {
	return laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, panel)
	})
}

func TestAPitchOfTheAnvilStaysOutOfTheForgesReach(t *testing.T) {
	pitches := &[]pitch{}
	store := pitchStore{mu: &sync.Mutex{}, pitches: pitches}
	panel, resource := pitchDesk(store)
	client := tests.New(t, withPanel(panel))
	title := func(slug string) *models.Publication {
		publication, err := model.Query[models.Publication]().WhereEq("slug", slug).First(client.Context())
		if err != nil {
			t.Fatal(err)
		}
		return &publication
	}
	forge, anvil := title("forge"), title("anvil")
	editor, err := model.Query[models.User]().WhereEq("role", models.RoleEditor).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	*pitches = []pitch{
		{Title: "Embedded Rust in production", Angle: "Field reports", PublicationID: forge.ID},
		{Title: "Soldering for software people", Angle: "A first kit", PublicationID: anvil.ID},
	}

	halogentest.AssertStoreTenantIsolation(t, client, "pitches", resource, store, &editor, forge, &(*pitches)[1])
}
