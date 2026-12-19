// Package plugins holds fixtures of plugins in The Forge that its magazine
// places nowhere: a plugin that installs a table of its own in both panels,
// adds an action and a column to every resource, grants an ability ahead of
// a policy and brings a second factor, which the profile turns off. It keeps a package of its own, since
// each package migrates its test database once and the plugin's table must
// be among its migrations.
package plugins

import (
	"context"
	"net/http"
	"slices"
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	haloschema "halogenhq.dev/halogen/schema"

	"demo/bootstrap"
	"demo/models"
	"demo/tests"
)

var panels = halogen.For[models.User]()

// It installs a table of its own, and shows on every resource's list.
type pins struct{ installs *[]*laravel.Registrar }

func (pins) ID() string  { return "pins" }
func (pins) Schema() int { return 1 }

func (pins) Register(panel *halogen.Panel[models.User]) {
	panel.AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "pins", fstest.MapFS{"pins.js": {Data: []byte("export {};\n")}}, "pins.js").
		Components("PinsBanner", "PinsNotice").Schema(1))
	panel.RenderHooks(
		panels.NewRenderHook(haloschema.RenderHookBodyEnd, "PinsBanner").Props(map[string]string{"text": "Pinned"}),
		panels.NewRenderHook(haloschema.RenderHookBodyEnd, "PinsNotice").
			PropsFunc(func(_ context.Context, _ *models.User, page halogen.HookPage) (any, error) {
				return map[string]string{"resource": page.Resource}, nil
			}),
	)
	panel.ResourcesFunc(func(_ halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
		return additions.AddRecordAction(action.NewPanelRecordAction[models.User](pin{})).
			AddColumn(halogen.NewPanelColumn("pinned", pinned).Label("Pinned"))
	})
}

func (p pins) Install(app *laravel.Registrar) error {
	*p.installs = append(*p.installs, app)
	app.Migrations(db.Migration{Name: "2026_12_13_000000_create_pins_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "pins", func(table *schema.Blueprint) {
			table.ID()
			table.String("resource")
			table.String("record_key")
		})
	}})
	return nil
}

func pinned(ctx context.Context, slug string, keys []string, _ *models.User) (map[string]any, error) {
	held, err := db.Table("pins").Where("resource", "=", slug).WhereIn("record_key", keys).Pluck[string](ctx, "record_key")
	values := map[string]any{}
	for _, key := range held {
		values[key] = "yes"
	}
	return values, err
}

type pin struct{}

func (pin) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Icon(haloschema.IconPin)
}

func (pin) Handle(ctx context.Context, _ *models.User, resource, key string, _ struct{}) (*action.Result, error) {
	return action.Success("Pinned."), db.Table("pins").Insert(ctx, db.Values{"resource": resource, "record_key": key})
}

func forge(t *testing.T, configure func(panel *halogen.Panel[models.User])) (*laraveltest.Client, *[]*laravel.Registrar) {
	installs := new([]*laravel.Registrar)
	options := bootstrap.Options()
	for _, pkg := range options.Packages {
		panel, ok := pkg.(*halogen.Panel[models.User])
		if !ok {
			continue
		}
		panel.Plugins(pins{installs})
		if panel.ID() == "admin" && configure != nil {
			configure(panel)
		}
	}

	return tests.NewOf(t, options), installs
}

func TestAPluginInstallsItsTableOnceForBothPanelsAndPinsEveryResource(t *testing.T) {
	client, installs := forge(t, nil)
	for i, app := range *installs {
		if slices.Contains((*installs)[:i], app) {
			t.Error("the plugin installed twice in one application")
		}
	}
	editor := tests.As(t, client, models.RoleEditor)
	list := editor.Get("/admin/forge/categories").AssertOK()
	key := list.Prop[string]("records.data.0.slug")
	halogentest.CallAction(editor, "/admin/forge/categories/"+key, "pin", nil).AssertOK()
	list = editor.Get("/admin/forge/categories").AssertOK().AssertProp("records.data.0.pinned", "yes")
	columns := list.Prop[[]map[string]any]("resource.table.columns")
	if !slices.ContainsFunc(columns, func(column map[string]any) bool { return column["name"] == "pinned" }) {
		t.Errorf("the categories' list has no pinned column: %v", columns)
	}
}

func TestAGrantHookDeniesWhatThePolicyAllows(t *testing.T) {
	client, _ := forge(t, func(panel *halogen.Panel[models.User]) {
		panel.AuthorizeFunc(func(_ context.Context, _ *models.User, ability halogen.PolicyAbility) (*bool, error) {
			if ability.Name == "PostPolicy::create" {
				return new(false), nil
			}
			return nil, nil
		})
	})
	editor := tests.As(t, client, models.RoleEditor)
	editor.Get("/admin/forge/posts").AssertOK()
	editor.Get("/admin/forge/posts/create").AssertForbidden()
}

func TestAPluginsSecondFactorChallengesAfterThePassword(t *testing.T) {
	sms := halogentest.NewFakeMultiFactorAuthenticationProvider[models.User]("sms")
	client, _ := forge(t, func(panel *halogen.Panel[models.User]) { panel.MultiFactorAuthenticationProvider(sms) })
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	sms.Enable(author)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{"email": author.Email, "password": "password"}).
		AssertRedirect("/admin/multi-factor-authentication/challenge")
	page := browser.Get("/admin/multi-factor-authentication/challenge?provider=sms").AssertOK()
	if providers := page.Prop[[]map[string]any]("providers"); len(providers) == 0 || providers[len(providers)-1]["id"] != "sms" {
		t.Errorf("the challenge offers %v", providers)
	}
	sms.AssertPreparedFor(t, author)
	browser.PostJSON("/admin/multi-factor-authentication/challenge", map[string]string{"provider": "sms", "code": "000000"}).AssertUnprocessable()
	browser.PostJSON("/admin/multi-factor-authentication/challenge", map[string]string{"provider": "sms", "code": "123456"}).AssertRedirectContains("/admin")
	sms.AssertVerifiedFor(t, author)
	confirming := tests.AsUser(client.NewBrowser(), author).WithoutRedirects()
	confirming.Get("/admin/confirm-password").AssertOK().AssertProp("provider", "sms")
	confirming.PostJSON("/admin/confirm-password", map[string]string{"provider": "sms", "code": "000000"}).AssertUnprocessable()
	confirming.PostJSON("/admin/confirm-password", map[string]string{"provider": "sms", "code": "123456"}).AssertRedirect("/admin")
	tests.AsUser(client, author).Get("/admin/forge/profile").AssertOK().
		AssertProp("multiFactorAuthentication.providers.0.id", "sms").
		AssertProp("multiFactorAuthentication.providers.0.isEnabled", true)
}

// The plugin's codes by text message, which a user turns off from their
// profile.
type smsCodes struct {
	*halogentest.FakeMultiFactorAuthenticationProvider[models.User]
}

func (s smsCodes) Actions() []accounts.PanelAction {
	return []accounts.PanelAction{action.NewPanelAction(turnOffSms(s))}
}

type turnOffSms smsCodes

func (turnOffSms) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Turn off")
}

func (s turnOffSms) Authorize(_ context.Context, user *models.User) error {
	return auth.Allow(s.IsEnabled(user))
}

func (s turnOffSms) Handle(ctx context.Context, user *models.User, _ struct{}) (*action.Result, error) {
	return action.Success("Codes by text message are off."), s.Disable(ctx, user)
}

func TestAPluginsSecondFactorTurnsOffOnceItsUserConfirms(t *testing.T) {
	sms := halogentest.NewFakeMultiFactorAuthenticationProvider[models.User]("sms")
	client, _ := forge(t, func(panel *halogen.Panel[models.User]) { panel.MultiFactorAuthenticationProvider(smsCodes{sms}) })
	tests.Grant(t, client.Context(), "TurnOffSms::authorize")
	client.Freeze()
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	sms.Enable(author)
	const turnOff = "/admin/forge/multi-factor-authentication/sms/actions/turn-off-sms"
	tests.AsUser(client.NewBrowser(), author).PostJSON(turnOff, nil).AssertStatus(http.StatusLocked)
	if !sms.IsEnabled(author) {
		t.Fatal("a refused run turned the factor off")
	}
	tests.AsUser(halogentest.WithPasswordConfirmed(client.NewBrowser(), author), author).
		WithoutRedirects().From("/admin/forge/profile").PostJSON(turnOff, nil).AssertRedirect("/admin/forge/profile")
	if sms.IsEnabled(author) {
		t.Error("the factor is still on")
	}
	tests.AsUser(client.NewBrowser(), author).PostJSON(turnOff, nil).AssertForbidden()
}

var pinsSchemas = fstest.MapFS{
	"pins-banner.schema.json": {Data: []byte(`{"type":"object","properties":{"text":{"type":"string"}},"required":["text"],"additionalProperties":false}`)},
	"pins-notice.schema.json": {Data: []byte(`{"type":"object","properties":{"resource":{"type":"string"}},"required":["resource"],"additionalProperties":false}`)},
}

func TestThePinsPluginConformsAndComputesItsNoticeForThePage(t *testing.T) {
	client, _ := forge(t, nil)
	for _, pkg := range bootstrap.Options().Packages {
		if panel, ok := pkg.(*halogen.Panel[models.User]); ok && panel.ID() == "admin" {
			halogentest.AssertPluginConforms(t, panel.Plugins(pins{new([]*laravel.Registrar)}), "pins", pinsSchemas)
		}
	}
	page := tests.As(t, client, models.RoleEditor).Get("/admin/forge/posts").AssertOK()
	props := halogentest.AssertRenderHookProps(t, page, "PinsNotice", pinsSchemas["pins-notice.schema.json"].Data)
	if props.(map[string]any)["resource"] != "posts" {
		t.Errorf("the notice computed %v", props)
	}
}
