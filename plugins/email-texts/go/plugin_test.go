package emailtexts_test

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	halogenschema "halogenhq.dev/halogen/schema"

	emailtexts "github.com/halogenhq/halogen-email-texts/go"
)

const (
	text   = "/admin/email-texts/order-shipped/en"
	button = `<span data-type="mergeTag" data-id="track_button">{{ track_button }}</span>`
)

// Ada changes the texts, Bao reads them, and Chi does neither.
type user struct {
	ID int64 `json:"id"`
}

var ada, bao, chi = user{ID: 1}, user{ID: 2}, user{ID: 3}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }

func (u user) CanViewEmailTexts() bool   { return u != chi }
func (u user) CanManageEmailTexts() bool { return u == ada }
func (user) TestEmailAddress() string    { return "ada@example.com" }

func (*user) Tenants(ctx context.Context) ([]team, error) {
	return model.Query[team]().OrderBy("id").Get(ctx)
}

func (*user) CanAccessTenant(context.Context, *team) (bool, error) { return true, nil }

// team is the tenant of the panel with teams.
type team struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
	Slug string `json:"slug"`
}

func (t team) TenantName() string { return t.Name }

func (team) RouteKeyName() string { return "slug" }

var fixtures = []db.Migration{{Name: "2026_12_17_000001_create_teams_table", Run: func(ctx context.Context) error {
	return schema.Create(ctx, "teams", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("slug")
	})
}}}

// orderShipped is an email of the application, or of a team where it has one.
type orderShipped struct {
	customer string
	team     int64
}

var orderShippedText = emailtexts.NewEmail[orderShipped]("order-shipped").
	Label("Order shipped").
	Description("It goes out as the parcel leaves.").
	Tags(
		form.Option("customer_name", "Customer name"),
		form.Option("order_number", "Order number"),
		form.Option("track_button", "Track button"),
	).
	HTMLTags("track_button").
	RequiredTags("track_button").
	DefaultFunc(func(ctx context.Context) emailtexts.DefaultText {
		if strings.HasPrefix(lang.Locale(ctx), "vi") {
			return emailtexts.DefaultText{Subject: "Đơn {{ order_number }} đã đi", Body: "<p>{{ track_button }}</p>"}
		}

		return emailtexts.DefaultText{
			Subject: "Order {{ order_number }} is on its way",
			Body:    "<p>Hi {{ customer_name }},</p><p>{{ track_button }}</p>",
		}
	}).
	ValueFunc(func(ctx context.Context, email orderShipped, tag string) (emailtexts.Value, error) {
		switch tag {
		case "customer_name":
			return emailtexts.Text(email.customer), nil
		case "order_number":
			return emailtexts.Text("#7"), nil
		}

		return emailtexts.Button(ctx, "Track", "https://example.com/track?a=1&b=2")
	}).
	SampleFunc(func(context.Context) (orderShipped, error) { return orderShipped{customer: "Sample"}, nil })

func (m orderShipped) Build(ctx context.Context) mail.Message {
	if m.team > 0 {
		return orderShippedText.TenantMessage(ctx, m.team, m)
	}

	return orderShippedText.Message(ctx, m)
}

// broken is an email whose sample fails.
type broken struct{}

func (broken) Build(context.Context) mail.Message { return mail.Message{} }

var brokenText = emailtexts.NewEmail[broken]("broken").
	Label("Broken").
	DefaultFunc(func(context.Context) emailtexts.DefaultText {
		return emailtexts.DefaultText{Subject: "Broken", Body: "<p>Broken</p>"}
	}).
	ValueFunc(func(context.Context, broken, string) (emailtexts.Value, error) { return emailtexts.Text(""), nil }).
	SampleFunc(func(context.Context) (broken, error) { return broken{}, errors.New("no sample") })

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

func plugin() *emailtexts.Plugin[user] {
	return emailtexts.New[user]().Emails(orderShippedText, brokenText).
		Locale("en", "English").Locale("vi", "Tiếng Việt").Locale("fr", "Français")
}

func panel(plugin *emailtexts.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin)
}

func teamsPanel(plugin *emailtexts.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Tenant[team]().Plugins(plugin)
}

// app is the application with the panel, on SQLite, or on the database that
// DATABASE_URL names.
type app struct {
	*laraveltest.Client
	t *testing.T
}

func newApp(t *testing.T, panel *halogen.Panel[user]) *app {
	t.Helper()

	return &app{laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages:   []laravel.Package{panel},
		Migrations: fixtures,
	},
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	), t}
}

func (a *app) must(err error) {
	a.t.Helper()
	if err != nil {
		a.t.Fatal(err)
	}
}

func (a *app) save(url, version, subject, body string) *webtest.Response {
	a.t.Helper()

	return a.ActingAs(&ada).WithoutRedirects().WithHeader("If-Match", version).PatchJSON(url, map[string]any{"subject": subject, "body": body})
}

// version returns the version of the text that its edit page shows.
func (a *app) version() string {
	a.t.Helper()

	return a.ActingAs(&ada).Get(text + "/edit").AssertOK().Prop[string]("record.$version")
}

func (a *app) reset(editor *user) *webtest.Response {
	a.t.Helper()

	return halogentest.CallAction(a.ActingAs(editor).WithoutRedirects().Client, text, "reset-text", nil)
}

// sent returns email as it goes out in locale.
func (a *app) sent(email orderShipped, locale string) *mail.Email {
	a.t.Helper()
	rendered, err := mail.Locale(locale).Render(a.Context(), email)
	a.must(err)

	return rendered
}

func (a *app) assertSubject(email orderShipped, locale, want string) {
	a.t.Helper()
	if subject := a.sent(email, locale).Subject; subject != want {
		a.t.Errorf("the subject in %s is %q, not %q", locale, subject, want)
	}
}

// leave keeps a text as an older release of the application left it.
func (a *app) leave(locale, subject, body string) {
	a.t.Helper()
	now := date.Now(a.Context())
	a.must(db.Table("halogen_email_texts").Insert(a.Context(), db.Values{
		"email": "order-shipped", "tenant": "", "locale": locale, "subject": subject, "body": body,
		"revision": 1, "created_at": now, "updated_at": now,
	}))
	a.must(cache.Forget(a.Context(), "halogen-email-texts:"))
}

func body(words string) string { return "<p>" + words + "</p><p>" + button + "</p>" }

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS(filepath.Join("resources", "js", "halogen"))
	halogentest.AssertPluginConforms(t, panel(plugin()), "email-texts", schemas)
	halogentest.AssertPluginConforms(t, panel(emailtexts.New[user]()), "email-texts", schemas)
	halogentest.AssertPluginConforms(t, panel(plugin().NavigationGroup("Website")), "email-texts", schemas)
	halogentest.AssertPluginConforms(t, teamsPanel(plugin().TenantTexts()), "email-texts", schemas)
}

func TestTheStoreConforms(t *testing.T) {
	bound := plugin()
	a := newApp(t, panel(bound))
	data := form.NewFormData(&emailtexts.LanguageText{})
	data.Set(&data.Record().Subject, "Ours")
	data.Set(&data.Record().Body, body("Ours"))
	halogentest.AssertStoreConforms(t, a.Context(), emailtexts.TextsOf(bound, orderShippedText),
		halogentest.NewStoreFixtures(&ada, func(t *emailtexts.LanguageText) *string { return &t.Locale }, "en", "vi", "fr").
			Outside("de").Update("en", data))
}

func TestThePluginRefusesAnEmailThatLacksAPart(t *testing.T) {
	again := emailtexts.NewEmail[broken]("order-shipped")
	err := emailtexts.New[user]().Emails(orderShippedText, again.RequiredTags("link")).CheckSettings()
	if err == nil {
		t.Fatal("the plugin takes an email without a part")
	}
	for _, want := range []string{"two of its emails", "no Label", "no DefaultFunc", "no ValueFunc", "no SampleFunc", `no tag "link"`} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("the plugin doesn't say %q: %v", want, err)
		}
	}
}

func TestTheCodesTextGoesOutUntilTheTeamChangesIt(t *testing.T) {
	a := newApp(t, panel(plugin()))
	email := a.sent(orderShipped{customer: "Ada & <Co>"}, "en")
	if email.Subject != "Order #7 is on its way" {
		t.Errorf("the subject is %q", email.Subject)
	}
	for _, want := range []string{"Hi Ada &amp; &lt;Co&gt;,", "track?a=1&amp;b=2"} {
		if !strings.Contains(email.HTML, want) {
			t.Errorf("the email lacks %q: %s", want, email.HTML)
		}
	}
	if strings.Contains(email.HTML, "<p></p>") || strings.Contains(email.HTML, "mergeTag") {
		t.Errorf("the email holds a tag's element: %s", email.HTML)
	}
	for _, want := range []string{"Hi Ada & <Co>,", "Track: https://example.com/track?a=1&b=2"} {
		if !strings.Contains(email.Text, want) {
			t.Errorf("the text lacks %q: %s", want, email.Text)
		}
	}

	a.save(text, "*", "Off it goes: {{ customer_name }}", body("On its way.")).AssertFound()
	email = a.sent(orderShipped{customer: "Ada & <Co>"}, "en")
	if email.Subject != "Off it goes: Ada & <Co>" || !strings.Contains(email.HTML, "On its way.") {
		t.Errorf("the email is %q: %s", email.Subject, email.HTML)
	}
	a.assertSubject(orderShipped{}, "vi", "Đơn #7 đã đi")
}

func TestALanguageWithoutATextReadsItsParentsThenTheFallbacksWhereTheCodeHasNone(t *testing.T) {
	a := newApp(t, panel(plugin()))
	a.leave("en", "English", body("English"))
	// The code speaks Vietnamese and no French, so a French reader gets the
	// team's English.
	for locale, want := range map[string]string{"en-GB": "English", "fr": "English", "vi": "Đơn #7 đã đi"} {
		a.assertSubject(orderShipped{}, locale, want)
	}
	a.leave("vi", "Tiếng Việt", body("Tiếng Việt"))
	for _, locale := range []string{"vi_VN", "vi"} {
		a.assertSubject(orderShipped{}, locale, "Tiếng Việt")
	}
}

func TestALanguageWithoutATextShowsTheOneThatGoesOut(t *testing.T) {
	a := newApp(t, panel(plugin()))
	a.leave("en", "The team's", body("The team's"))
	a.assertSubject(orderShipped{}, "fr", "The team's")
	a.assertSubject(orderShipped{}, "vi", "Đơn #7 đã đi")

	a.ActingAs(&bao).Get("/admin/email-texts/order-shipped").AssertOK().
		AssertProp("records.data.1.subject", "Đơn {{ order_number }} đã đi").
		AssertProp("records.data.2.subject", "The team's").
		AssertProp("records.data.2.state", "default")
	a.ActingAs(&ada).Get("/admin/email-texts/order-shipped/fr/edit").AssertOK().
		AssertProp("record.subject", "The team's").
		AssertProp("record.preview.subject", "The team's").
		AssertProp("record.default_subject", "The team's")
}

func TestTheLanguagesAreThePanelsContentLocales(t *testing.T) {
	a := newApp(t, panel(emailtexts.New[user]().Emails(orderShippedText)).ContentLocale("en", "English").ContentLocale("fr", "French"))
	a.ActingAs(&bao).Get("/admin/email-texts/order-shipped").AssertOK().
		AssertProp("records.total", 2).
		AssertProp("records.data.1.locale", "fr").
		AssertProp("records.data.1.language", "French")
}

func TestATextWhoseTagIsGoneIsMarkedAndTheDefaultGoesOut(t *testing.T) {
	a := newApp(t, panel(plugin()))
	a.leave("en", "Hi {{ nickname }}", body("Hi"))
	a.leave("vi", "Chào", "<p>Chào</p>")
	a.assertSubject(orderShipped{}, "en", "Order #7 is on its way")
	a.assertSubject(orderShipped{}, "vi", "Đơn #7 đã đi")

	a.ActingAs(&bao).Get("/admin/email-texts/order-shipped").AssertOK().
		AssertProp("records.data.0.language", "English").
		AssertProp("records.data.0.state", "needs_attention").
		AssertProp("records.data.1.state", "needs_attention")
	a.ActingAs(&ada).Get(text+"/edit").AssertOK().
		AssertProp("heading.subheading", "This text isn't sent, because the email has no {{ nickname }} any more. The default goes out.")
}

func TestASaveRefusesATagThatTheEmailHasntAndKeepsTheOnesItNeeds(t *testing.T) {
	a := newApp(t, panel(plugin()))
	a.save(text, "*", "Hi {{ nickname }}", body("Hi")).AssertInvalid("subject")
	// A subject is text, so it takes no tag of HTML.
	a.save(text, "*", "{{ track_button }}", body("Hi")).AssertInvalid("subject")
	a.save(text, "*", "Hi", "<p>Hi</p>").AssertInvalid("body")
	a.AssertDatabaseCount("halogen_email_texts", 0)
}

func TestASaveOverAnOlderVersionWritesNothing(t *testing.T) {
	a := newApp(t, panel(plugin()))
	opened := a.version()
	a.save(text, opened, "First", body("First")).AssertFound()
	a.save(text, opened, "Late", body("Late"))
	a.assertSubject(orderShipped{}, "en", "First")
	a.save(text, a.version(), "Second", body("Second")).AssertFound()
	a.assertSubject(orderShipped{}, "en", "Second")
}

func TestASaveFromBeforeAResetWritesNothingOverTheTextAfterIt(t *testing.T) {
	a := newApp(t, panel(plugin()))
	a.save(text, "*", "Before", body("Before")).AssertFound()
	opened := a.version()
	a.reset(&ada).AssertFound()
	a.save(text, "*", "After", body("After")).AssertFound()
	a.save(text, opened, "Late", body("Late"))
	a.assertSubject(orderShipped{}, "en", "After")
}

func TestThePreviewDrawsTheSampleAroundTheDraft(t *testing.T) {
	a := newApp(t, panel(plugin()))
	page := a.ActingAs(&bao).Get(text).AssertOK().
		AssertProp("record.preview.values.customer_name", map[string]any{"text": "Sample"}).
		AssertProp("record.preview.subject", "Order {{ order_number }} is on its way")
	if tag := page.Prop[string]("record.preview.values.track_button.html"); !strings.Contains(tag, "track?a=1&amp;b=2") {
		t.Errorf("the button is %s", tag)
	}
	if frame := page.Prop[string]("record.preview.frame"); strings.Count(frame, "<!--halogen-email-body-->") != 1 {
		t.Errorf("the frame is %s", frame)
	}
	described, err := os.ReadFile(filepath.Join("resources", "js", "halogen", "email-texts-preview.schema.json"))
	a.must(err)
	halogentest.AssertCustomProps(t, "EmailTextsPreview", described, page.Prop[any]("resource"))

	a.ActingAs(&bao).Get("/admin/email-texts/broken/en").AssertOK().AssertProp("record.preview.frame", nil)
}

func TestATestSendsTheSavedTextOverTheSamplesValues(t *testing.T) {
	a := newApp(t, panel(plugin()))
	a.save(text, "*", "Hi {{ customer_name }}", body("Hi")).AssertFound()
	outbox := mailtest.New(a)
	halogentest.CallAction(a.ActingAs(&bao).WithoutRedirects().Client, text, "send-test", map[string]any{"address": "bao@example.com"}).AssertForbidden()
	halogentest.CallAction(a.ActingAs(&ada).WithoutRedirects().Client, text, "send-test", map[string]any{"address": "ada@example.com"}).AssertFound()
	outbox.AssertSentTimes[orderShipped](1)
	outbox.AssertSent(func(_ orderShipped, email *mail.Email) bool {
		return email.Subject == "[Test] Hi Sample" && email.HasTo("ada@example.com")
	})
}

func TestATestThatFailsPointsToTheLog(t *testing.T) {
	a := newApp(t, panel(plugin()))
	page, editor := "/admin/email-texts/broken/en", a.ActingAs(&ada)
	halogentest.CallAction(editor.WithoutRedirects().Client, page, "send-test", map[string]any{"address": "ada@example.com"}).AssertFound()
	halogentest.AssertNotification(t, editor.Get(page).AssertOK(),
		halogen.NewNotification("The test can't be sent.").Body("The application's log says why.").Status(halogenschema.StatusDanger))
}

func TestAResetTakesTheTextAway(t *testing.T) {
	a := newApp(t, panel(plugin()))
	a.save(text, "*", "Ours", body("Ours")).AssertFound()
	a.reset(&bao).AssertForbidden()
	a.assertSubject(orderShipped{}, "en", "Ours")
	a.reset(&ada).AssertFound()
	a.assertSubject(orderShipped{}, "en", "Order #7 is on its way")
}

func TestThoseWhoOnlyReadChangeNothingAndOthersSeeNothing(t *testing.T) {
	a := newApp(t, panel(plugin()))
	a.ActingAs(&chi).Get(text).AssertForbidden()
	a.ActingAs(&bao).Get(text + "/edit").AssertForbidden()
	a.ActingAs(&ada).Get("/admin/email-texts/order-shipped/de").AssertNotFound()
}

func TestEachTenantHasTextsOfItsOwnOverTheApplications(t *testing.T) {
	a := newApp(t, teamsPanel(plugin().TenantTexts()))
	for _, each := range []team{{Name: "The Forge", Slug: "forge"}, {Name: "The Anvil", Slug: "anvil"}} {
		a.must(model.Create(a.Context(), &each))
	}
	a.leave("en", "Everyone's", body("Everyone's"))
	url := "/admin/forge/email-texts/order-shipped/en"
	a.ActingAs(&ada).Get(url).AssertOK().AssertProp("record.state", "default")
	a.ActingAs(&ada).Get(url+"/edit").AssertOK().AssertProp("record.subject", "Everyone's")
	a.save(url, "*", "The Forge's", body("The Forge's")).AssertFound()

	a.assertSubject(orderShipped{team: 1}, "en", "The Forge's")
	a.assertSubject(orderShipped{team: 2}, "en", "Everyone's")
	a.assertSubject(orderShipped{}, "en", "Everyone's")
	tenants, err := db.Table("halogen_email_texts").WhereEq("subject", "The Forge's").Pluck[string](a.Context(), "tenant")
	a.must(err)
	if !slices.Equal(tenants, []string{"1"}) {
		t.Errorf("the text is of the tenants %q", tenants)
	}
}

func TestTheWordsAreInVietnamese(t *testing.T) {
	encoded, err := os.ReadFile(filepath.Join("lang", "vi.json"))
	if err != nil {
		t.Fatal(err)
	}
	var words map[string]string
	if err := json.Unmarshal(encoded, &words); err != nil {
		t.Fatal(err)
	}
	files, err := fs.Glob(os.DirFS("."), "*.go")
	if err != nil {
		t.Fatal(err)
	}
	var source strings.Builder
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		code, err := os.ReadFile(file)
		if err != nil {
			t.Fatal(err)
		}
		source.Write(code)
	}
	for word := range words {
		if !strings.Contains(source.String(), strconv.Quote(word)) {
			t.Errorf("the plugin doesn't say %q", word)
		}
	}
}
