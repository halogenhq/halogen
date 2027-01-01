package halogen_test

import (
	"cmp"
	"context"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/table"
)

var (
	viewStaff = ability.New("StaffPolicy", "view_panel", func(context.Context, *staffer) error { return nil })
	seeTitles = ability.New("PostPolicy", "see_titles", func(context.Context, *staffer) error { return auth.Deny("No.") })
	readNotes = ability.NewRecord("ClippingPolicy", "read_notes", func(context.Context, *staffer, *clipping) error { return auth.Deny("No.") })
)

func writePosts() auth.Ability[staffer] {
	return func(context.Context, *staffer) error { return auth.Deny("No.") }
}

func editPost(*post) auth.Ability[staffer] { return staffersOnly() }

func TestAGrantHookAnswersBeforeEachNamedAbility(t *testing.T) {
	renderer := halogentest.NewFixtureRenderer()
	posts := halogen.For[staffer]().NewResource[post]().
		Policy(halogen.Policy[post, staffer]{ViewAny: staffersOnly, Create: writePosts, Update: editPost, Delete: editPost}).
		Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title).VisibleFor(seeTitles),
				table.NewTextColumn(&p.ID).VisibleFor(writePosts),
			)
		})
	var asked []halogen.PolicyAbility
	panel := halogen.NewPanel("admin", viewStaff).Renderer(renderer).Resources(posts).
		AuthorizeFunc(func(_ context.Context, user *staffer, ability halogen.PolicyAbility) (*bool, error) {
			asked = append(asked, ability)
			if ability.Name != "PostPolicy::create" && ability.Name != "PostPolicy::see_titles" {
				return nil, nil
			}
			return new(user.ID == 2), nil
		}).
		AuthorizeFunc(func(_ context.Context, _ *staffer, ability halogen.PolicyAbility) (*bool, error) {
			if ability.Name == "PostPolicy::create" {
				t.Error("a later hook runs once an earlier one answered")
			}
			return nil, nil
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	as := func(id int64) *webtest.Client {
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: id}) })
	}

	as(1).Get("/admin/posts/create").AssertForbidden()
	as(2).Get("/admin/posts/create").AssertOK()
	if !slices.Contains(asked, halogen.PolicyAbility{Name: "PostPolicy::create"}) {
		t.Errorf("the hook was asked %v", asked)
	}

	abilities := panel.Abilities(t.Context())
	var named []string
	for _, ability := range abilities {
		named = append(named, ability.Name)
	}
	want := []string{"StaffPolicy::view_panel", "PostPolicy::view_any", "PostPolicy::create", "PostPolicy::update", "PostPolicy::delete", "PostPolicy::see_titles"}
	if !slices.Equal(named, want) {
		t.Errorf("the inventory lists %v, want %v: the panel's access, then the posts' policy and the column's declared ability, and no plain function", named, want)
	}
	for _, name := range []string{"PostPolicy::create", "PostPolicy::see_titles"} {
		listed := slices.IndexFunc(abilities, func(ability halogen.PanelAbility) bool { return ability.Name == name })
		if listed < 0 || abilities[listed].Subject != halogen.AbilitySubjectResource || abilities[listed].Slug != "posts" || abilities[listed].Label != "posts" {
			t.Fatalf("the inventory lists %+v", abilities)
		}
		for id, want := range map[int64]bool{1: false, 2: true} {
			allowed, err := panel.Allows(context.Background(), &staffer{ID: id}, abilities[listed])
			if err != nil || allowed == nil || *allowed != want {
				t.Errorf("Allows answers %v, %v for %s and staffer %d, want %v", allowed, err, name, id, want)
			}
		}
	}
	update := slices.IndexFunc(abilities, func(ability halogen.PanelAbility) bool { return ability.Name == "PostPolicy::update" })
	if allowed, err := panel.Allows(context.Background(), &staffer{ID: 1}, abilities[update]); allowed != nil || err != nil || !abilities[update].TakesRecord {
		t.Errorf("Allows answers %v, %v for an ability over a record", allowed, err)
	}
}

func TestAGrantHookAnswersARecordPagesOwnAbility(t *testing.T) {
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}, versions: map[string]string{"hanoi.png": "7:1024"}}
	note := halogen.For[staffer]().NewRecordPage[clippingNote, clipping]("Note").VisibleFor(readNotes).
		Form(func(n *clippingNote) *form.Form { return form.New(form.NewTextInput(&n.Note)) }).
		MountFunc(func(_ context.Context, _ *staffer, c *clipping) (*clippingNote, error) {
			return &clippingNote{Note: c.Note}, nil
		})
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().
			RecordSubNavigation(halogen.For[staffer]().NewSubNavigation[clipping]().View().Edit().Page(note))).
		AuthorizeFunc(func(_ context.Context, user *staffer, ability halogen.PolicyAbility) (*bool, error) {
			if ability.Name != "ClippingPolicy::read_notes" || !ability.TakesRecord {
				return nil, nil
			}
			return new(user.ID == 1), nil
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	client.ActingAs(&staffer{ID: 1}).Get("/admin/clippings/hanoi.png/note").AssertOK()
	client.ActingAs(&staffer{ID: 2}).Get("/admin/clippings/hanoi.png/note").AssertForbidden()
	if !slices.ContainsFunc(panel.Abilities(t.Context()), func(ability halogen.PanelAbility) bool {
		return ability.Subject == halogen.AbilitySubjectResource && ability.Slug == "clippings" && ability.Name == "ClippingPolicy::read_notes" && ability.TakesRecord
	}) {
		t.Errorf("the inventory lists %+v", panel.Abilities(t.Context()))
	}
}

// A name that isn't one, and one name that two checks declare, would each leave a role's grant answering what it can't
// tell apart.
func TestAnAbilitysNameIsOneAndItsOwn(t *testing.T) {
	allow := func(context.Context, *user) error { return nil }
	notes := panels.NewResource[note]().Policy(open[note]()).
		Table(func(n *note) *table.Table {
			return table.New(
				table.NewTextColumn(&n.Title).VisibleFor(ability.New("PostPolicy", "ViewTitle", allow)),
				table.NewTextColumn(&n.Summary).VisibleFor(ability.New("PostPolicy", "view_body", allow)),
			)
		}).
		Form(func(n *note) *form.Form {
			return form.New(form.NewTextInput(&n.Summary).VisibleFor(ability.New("PostPolicy", "view_body", allow)))
		})
	owned := open[note]()
	owned.Owner = "post policy"
	drafts := panels.NewResource[note]().Slug("drafts").Policy(owned).
		Table(func(n *note) *table.Table { return table.New(table.NewTextColumn(&n.Title)) })
	message := boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Resources(notes, drafts))

	for _, want := range []string{
		`its policy's Owner "post policy" names no ability, since the owner isn't an identifier`,
		`its ability "PostPolicy", "ViewTitle" names nothing: the method isn't in snake case`,
		"two of its abilities declare PostPolicy::view_body, each with a check of its own",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

// Only a declared ability says its name, so the panel never runs a plain function to learn one.
func TestABootNeverCallsAPlainAbility(t *testing.T) {
	var called []string
	plain := func(where string) func() auth.Ability[staffer] {
		return func() auth.Ability[staffer] {
			called = append(called, where)
			return func(context.Context, *staffer) error { return nil }
		}
	}
	each := func(*note) auth.Ability[staffer] { return staffersOnly() }
	notes := halogen.For[staffer]().NewResource[note]().
		Policy(halogen.Policy[note, staffer]{ViewAny: plain("ViewAny"), Create: plain("Create"), Update: each, Delete: each}).
		Form(func(n *note) *form.Form {
			return form.New(
				form.NewTextInput(&n.Title).Required(),
				form.NewTextInput(&n.Summary).VisibleFor(plain("field")).EditableFor(plain("editable")),
			)
		}).
		Table(func(n *note) *table.Table {
			return table.New(table.NewTextColumn(&n.Title).VisibleFor(plain("column"))).ReadOnlyFor(plain("read-only"))
		})
	panel := halogen.NewPanel("admin", plain("access")).Renderer(halogentest.NewFixtureRenderer()).Resources(notes).
		NavigationItems(navigation.NewItem("Docs").URL("https://example.com").VisibleFor(plain("navigation"))).
		Pages(halogen.NewPage[preferences]("Preferences", plain("page")).SubmitFor(plain("submit")).
			Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) })).
		Dashboards(halogen.For[staffer]().NewDashboard[struct{}]("audience").Title("Audience").VisibleFor(plain("dashboard")))
	laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	if abilities := panel.Abilities(t.Context()); len(called) > 0 || len(abilities) != 4 {
		t.Errorf("the boot called %v, and the panel lists %+v: the notes' policy alone", called, abilities)
	}
}

// A grant of PostPolicy::create would answer both resources and the navigation item, each with a check of its own.
func TestAPolicyNameThatAModelGivesIsOnePolicysAlone(t *testing.T) {
	resource := func(slug string, policy halogen.Policy[post, user]) *halogen.Resource[post, user] {
		return panels.NewResource[post]().Slug(slug).Policy(policy).
			Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	}
	create := ability.New("PostPolicy", "create", func(context.Context, *user) error { return nil })
	message := boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).
		Resources(resource("posts", open[post]()), resource("drafts", open[post]())).
		NavigationItems(navigation.NewItem("Write").URL("/admin/posts/create").VisibleFor(create)))

	for _, want := range []string{
		"its posts and drafts resources' policies both go by PostPolicy, which the posts resource's takes from its model: give each policy an Owner of its own, or both the same Owner to share their grants",
		"its posts resource's policy goes by PostPolicy, which it takes from its model, and an ability that ability.New declares does too: give the policy an Owner",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestOneOwnerSharesAPolicysNameOnPurpose(t *testing.T) {
	shared := func(slug string) *halogen.Resource[post, user] {
		policy := open[post]()
		policy.Owner = "PostPolicy"

		return panels.NewResource[post]().Slug(slug).Policy(policy).
			Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	}
	create := ability.New("PostPolicy", "create", func(context.Context, *user) error { return nil })
	panel := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).
		Resources(shared("posts"), shared("drafts")).
		NavigationItems(navigation.NewItem("Write").URL("/admin/posts/create").VisibleFor(create))
	halogentest.AssertPanelBoots(t, panel)

	var listed []string
	for _, ability := range panel.Abilities(t.Context()) {
		if ability.Name == "PostPolicy::create" {
			listed = append(listed, cmp.Or(ability.Slug, "the panel"))
		}
	}
	if want := []string{"the panel", "posts", "drafts"}; !slices.Equal(listed, want) {
		t.Errorf("PostPolicy::create is listed for %v, want %v", listed, want)
	}
}

// A plugin's second factor, codes by text message, which a user turns off.
type textedCodes struct {
	*halogentest.FakeMultiFactorAuthenticationProvider[staffer]
}

func (textedCodes) Actions() []accounts.PanelAction {
	return []accounts.PanelAction{action.NewPanelAction(turnOffTexts{})}
}

type turnOffTexts struct{}

func (turnOffTexts) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Turn off")
}

func (turnOffTexts) Authorize(context.Context, *staffer) error { return nil }

func (turnOffTexts) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	return nil, nil
}

func TestThePanelListsItsSecondFactorsActions(t *testing.T) {
	profile := halogen.NewPage[address]("Profile", viewStaff).
		Form(func(p *address) *form.Form { return form.New(form.NewTextInput(&p.Email)) }).
		MountFunc(func(context.Context, *staffer) (*address, error) { return &address{}, nil }).
		SubmitFunc(func(context.Context, *staffer, address) (*halogen.Notification, error) { return nil, nil })
	panel := halogen.NewPanel("admin", viewStaff).Renderer(halogentest.NewFixtureRenderer()).Profile(profile).
		MultiFactorAuthenticationProvider(textedCodes{halogentest.NewFakeMultiFactorAuthenticationProvider[staffer]("sms")})
	halogentest.AssertPanelBoots(t, panel)

	abilities := panel.Abilities(t.Context())
	if len(abilities) < 2 || abilities[1].Name != "TurnOffTexts::authorize" || abilities[1].Subject != halogen.AbilitySubjectPanel {
		t.Errorf("the inventory lists %+v, want the second factor's action after the panel's access", abilities)
	}
}

// mark is an action of a generic type, which every instance would share one grant by.
type mark[D any] struct{ owner string }

func (m mark[D]) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Name("mark-" + strings.ToLower(m.owner)).AbilityOwner(m.owner)
}

func (mark[D]) Authorize(context.Context, *staffer, *post) error { return auth.Deny("No.") }

func (mark[D]) Handle(context.Context, *post, *staffer, struct{}) (*action.Result, error) {
	return nil, nil
}

func markedPanel(actions ...action.Item) *halogen.Panel[staffer] {
	posts := halogen.For[staffer]().NewResource[post]().
		Policy(halogen.Policy[post, staffer]{ViewAny: staffersOnly, Create: writePosts, Update: editPost, Delete: editPost}).
		Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		RecordActions(actions...)

	return halogen.NewPanel("admin", viewStaff).Renderer(halogentest.NewFixtureRenderer()).Resources(posts)
}

func TestEachActionOfAGenericTypeIsGrantedByTheOwnerThatItNames(t *testing.T) {
	panel := markedPanel(action.NewRecordAction(mark[int]{"Approved"}), action.NewRecordAction(mark[string]{"Paid"}))
	halogentest.AssertPanelBoots(t, panel)
	var listed []string
	for _, ability := range panel.Abilities(t.Context()) {
		if strings.HasSuffix(ability.Name, "::authorize") {
			listed = append(listed, ability.Name)
		}
	}
	if !slices.Equal(listed, []string{"Approved::authorize", "Paid::authorize"}) {
		t.Errorf("the inventory lists %v", listed)
	}
}

func TestAnAbilityOwnerIsAnIdentifier(t *testing.T) {
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{markedPanel(action.NewRecordAction(mark[int]{"paid-invoice"}))}})
	if err == nil || !strings.Contains(err.Error(), `AbilityOwner "paid-invoice" names nothing`) {
		t.Errorf("the panel boots with %v", err)
	}
}

// A relation manager's export and import are its records' policy's, listed under the manager's resource, whose
// own resource here neither exports nor imports.
func TestThePanelListsARelationManagersExportAndImport(t *testing.T) {
	bookshelf := panels.NewRelationManager(func(s *shelf) *[]book { return &s.Books }).
		Form(func(b *book) *form.Form { return form.New(form.NewTextInput(&b.Title).Required()) }).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) }).
		Export(func(*book) *export.Exporter { return export.New() }).
		Import(func(b *book) *imports.Importer { return imports.New(imports.NewColumn(&b.Title).RequiredMapping()) })
	panel := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).
		DatabaseNotifications(databasenotifications.New("notifications")).
		Resources(shelves(bookshelf), books()).
		AuthorizeFunc(func(_ context.Context, user *user, ability halogen.PolicyAbility) (*bool, error) {
			if user.ID != 7 || (ability.Name != "BookPolicy::export" && ability.Name != "BookPolicy::import") {
				return nil, nil
			}
			return new(false), nil
		})
	halogentest.AssertPanelBoots(t, panel)

	abilities := panel.Abilities(t.Context())
	listed := func(slug string) []string {
		var names []string
		for _, ability := range abilities {
			if ability.Subject == halogen.AbilitySubjectResource && ability.Slug == slug {
				names = append(names, ability.Name)
			}
		}
		return names
	}
	policy := func(owner string) []string {
		return []string{owner + "::view_any", owner + "::create", owner + "::update", owner + "::delete"}
	}
	if got, want := listed("books"), policy("BookPolicy"); !slices.Equal(got, want) {
		t.Errorf("the books list %v, want %v", got, want)
	}
	if got, want := listed("shelves"), append(policy("ShelfPolicy"), "BookPolicy::export", "BookPolicy::import"); !slices.Equal(got, want) {
		t.Errorf("the shelves list %v, want %v", got, want)
	}
	for _, name := range []string{"BookPolicy::export", "BookPolicy::import"} {
		at := slices.IndexFunc(abilities, func(ability halogen.PanelAbility) bool { return ability.Slug == "shelves" && ability.Name == name })
		if at < 0 {
			t.Fatalf("the shelves don't list %s", name)
		}
		for id, want := range map[int64]bool{7: false, 8: true} {
			allowed, err := panel.Allows(context.Background(), &user{ID: id}, abilities[at])
			if err != nil || allowed == nil || *allowed != want {
				t.Errorf("Allows answers %v, %v for %s and user %d, want %v", allowed, err, name, id, want)
			}
		}
	}
}

// Each staffer sets up a second factor and reads the clippings alone.
var (
	requiresSecondFactor = ability.New("SecurityPolicy", "requires_second_factor", func(context.Context, *staffer) error { return nil })
	readsClippingsOnly   = ability.New("SecurityPolicy", "reads_clippings_only", func(context.Context, *staffer) error { return nil })
)

// A hook that denies what a role lacks never lifts a check that restricts the user.
func TestAGrantHookLeavesARestrictionInPlace(t *testing.T) {
	sms := halogentest.NewFakeMultiFactorAuthenticationProvider[staffer]("sms")
	enrolled := &staffer{ID: 2}
	sms.Enable(enrolled)
	profile := halogen.NewPage[address]("Profile", staffersOnly).
		Form(func(p *address) *form.Form { return form.New(form.NewTextInput(&p.Email)) }).
		MountFunc(func(context.Context, *staffer) (*address, error) { return &address{}, nil }).
		SubmitFunc(func(context.Context, *staffer, address) (*halogen.Notification, error) { return nil, nil })
	clippings := halogen.NewStoreResource[clipping, staffer](clippings{rows: []clipping{{Name: "hanoi.png"}}}, func(c *clipping) *string { return &c.Name }).
		Policy(clippingPolicy()).
		WithoutCreatePage().WithoutEditPage().WithoutViewPage().RecordActions().
		Table(func(c *clipping) *table.Table {
			return table.New(table.NewTextColumn(&c.Name)).ReadOnlyFor(readsClippingsOnly)
		})
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).Profile(profile).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().Provider(sms).RequiredFor(requiresSecondFactor)).
		Resources(clippings).
		AuthorizeFunc(func(_ context.Context, _ *staffer, ability halogen.PolicyAbility) (*bool, error) {
			return new(ability.Name == "ClippingPolicy::view_any"), nil
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	client.Client.NewBrowser().WithoutRedirects().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) }).
		Get("/admin/clippings").AssertRedirect("/admin/multi-factor-authentication/set-up")
	client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, enrolled)
	}).
		Get("/admin/clippings").AssertOK().AssertProp("resource.table.readOnly", true)
	for _, listed := range panel.Abilities(t.Context()) {
		if strings.HasPrefix(listed.Name, "SecurityPolicy::") {
			t.Errorf("the panel lists %s, which restricts the user", listed.Name)
		}
	}
}

// A guest has no user whom a hook could answer about, so the policy alone decides what one sees.
func TestAGrantHookAnswersForAMemberWhereGuestsReadToo(t *testing.T) {
	guests := func() auth.GuestAbility[staffer] { return func(context.Context, *staffer) error { return nil } }
	each := func(*clipping) auth.Ability[staffer] { return staffersOnly() }
	store := foundClippings{clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}}
	resource := halogen.NewStoreResource(store, func(c *clipping) *string { return &c.Name }).
		Policy(halogen.Policy[clipping, staffer]{
			GuestViewAny: guests, GuestView: func(*clipping) auth.GuestAbility[staffer] { return guests() },
			Update: each, Delete: each,
		}).
		WithoutCreatePage().WithoutEditPage().RecordActions().
		Form(func(c *clipping) *form.Form { return form.New(form.NewTextInput(&c.Note)) }).
		Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name).Sortable()) })
	denied := ""
	panel := halogen.NewPanel("public", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).GuestAccess().Resources(resource).
		AuthorizeFunc(func(_ context.Context, user *staffer, ability halogen.PolicyAbility) (*bool, error) {
			if user.ID == 2 && ability.Name == denied {
				return new(false), nil
			}
			return nil, nil
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	for path, name := range map[string]string{"/public/clippings": "ClippingPolicy::view_any", "/public/clippings/hanoi.png": "ClippingPolicy::view"} {
		denied = name
		client.NewBrowser().Get(path).AssertOK()
		client.ActingAs(&staffer{ID: 1}).Get(path).AssertOK()
		client.ActingAs(&staffer{ID: 2}).Get(path).AssertForbidden()

		abilities := panel.Abilities(t.Context())
		listed := slices.IndexFunc(abilities, func(ability halogen.PanelAbility) bool { return ability.Name == name })
		if listed < 0 {
			t.Fatalf("the inventory lists %+v without %s", abilities, name)
		}
		if abilities[listed].TakesRecord {
			continue
		}
		for id, want := range map[int64]bool{1: true, 2: false} {
			allowed, err := panel.Allows(t.Context(), &staffer{ID: id}, abilities[listed])
			if err != nil || allowed == nil || *allowed != want {
				t.Errorf("Allows answers %v, %v for %s and staffer %d, want %v", allowed, err, name, id, want)
			}
		}
	}
}
