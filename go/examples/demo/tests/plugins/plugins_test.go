// Package plugins holds fixtures of plugins in The Forge that its magazine
// places nowhere: a plugin that installs a table of its own in both panels,
// adds an action and a column to every resource, grants an ability ahead of
// a policy and brings a second factor. It keeps a package of its own, since
// each package migrates its test database once and the plugin's table must
// be among its migrations.
package plugins

import (
	"context"
	"slices"
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	haloschema "halogenhq.dev/halogen/schema"

	"demo/bootstrap"
	"demo/models"
	"demo/tests"
)

// pins is a fixture plugin that keeps the records that staff pin in a
// table of its own, which it installs, and shows on every resource's list.
type pins struct{ installs *[]*laravel.Registrar }

func (pins) ID() string  { return "pins" }
func (pins) Schema() int { return 1 }

func (pins) Register(panel *halogen.Panel[models.User]) {
	panel.AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "pins", fstest.MapFS{"pins.js": {Data: []byte("export {};\n")}}, "pins.js").
		Components("PinsBanner", "PinsNotice").Schema(1))
	panel.RenderHooks(
		halogen.NewRenderHook[models.User](haloschema.RenderHookBodyEnd, "PinsBanner").Props(map[string]string{"text": "Pinned"}),
		halogen.NewRenderHook[models.User](haloschema.RenderHookBodyEnd, "PinsNotice").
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

// pinned returns "yes" for each of keys that the resource slug has pinned.
func pinned(ctx context.Context, slug string, keys []string, _ *models.User) (map[string]any, error) {
	held, err := db.Table("pins").Where("resource", "=", slug).WhereIn("record_key", keys).Pluck[string](ctx, "record_key")
	values := map[string]any{}
	for _, key := range held {
		values[key] = "yes"
	}
	return values, err
}

// pin pins a record of any resource, for whom its policy lets update it.
type pin struct{}

func (pin) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Icon("pin")
}

func (pin) Handle(ctx context.Context, _ *models.User, resource, key string, _ struct{}) (*action.Result, error) {
	return action.Success("Pinned."), db.Table("pins").Insert(ctx, db.Values{"resource": resource, "record_key": key})
}

// forge returns a client of The Forge whose admin panel and portal add the
// pins plugin and whatever configure adds to the admin panel, with the
// Registrars that the plugin installed in.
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

// staff returns the first staff member of role.
func staff(t *testing.T, client *laraveltest.Client, role models.Role) *models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return &user
}

// signedIn returns a browser of user past their second factor.
func signedIn(client *laraveltest.Client, user *models.User) *webtest.Client {
	return client.WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, user)
	}).Client
}

func TestAPluginInstallsItsTableOnceForBothPanelsAndPinsEveryResource(t *testing.T) {
	client, installs := forge(t, nil)
	for i, app := range *installs {
		if slices.Contains((*installs)[:i], app) {
			t.Error("the plugin installed twice in one application")
		}
	}
	editor := signedIn(client, staff(t, client, models.RoleEditor))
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
	editor := signedIn(client, staff(t, client, models.RoleEditor))
	editor.Get("/admin/forge/posts").AssertOK()
	editor.Get("/admin/forge/posts/create").AssertForbidden()
}

func TestAPluginsSecondFactorChallengesAfterThePassword(t *testing.T) {
	sms := halogentest.NewFakeMultiFactorAuthenticationProvider[models.User]("sms")
	client, _ := forge(t, func(panel *halogen.Panel[models.User]) { panel.MultiFactorAuthenticationProvider(sms) })
	author := staff(t, client, models.RoleAuthor)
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
	signedIn(client, author).Get("/admin/forge/profile").AssertOK().
		AssertProp("multiFactorAuthentication.providers.0.id", "sms").
		AssertProp("multiFactorAuthentication.providers.0.isEnabled", true)
}

// pinsSchemas are the schemas of the pins plugin's components' props.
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
	page := signedIn(client, staff(t, client, models.RoleEditor)).Get("/admin/forge/posts").AssertOK()
	props := halogentest.AssertRenderHookProps(t, page, "PinsNotice", pinsSchemas["pins-notice.schema.json"].Data)
	if props.(map[string]any)["resource"] != "posts" {
		t.Errorf("the notice computed %v", props)
	}
}
