// Package languages runs the panels of the Go edition's page "Translate a
// panel".
package languages

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	arabic "shop/docs/panels/languages/arabic"
	catalog "shop/docs/panels/languages/catalog"
	choice "shop/docs/panels/languages/choice"
	english "shop/docs/panels/languages/english"
	request "shop/docs/panels/languages/request"
	spanish "shop/docs/panels/languages/spanish"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func client(t *testing.T, panel *halogen.Panel[models.User]) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = panel
	}))
}

func TestThePanelsBoot(t *testing.T) {
	for _, panel := range []*halogen.Panel[models.User]{spanish.Panel(), arabic.Panel(), english.Panel(), request.Panel(), choice.Panel()} {
		halogentest.AssertPanelBoots(t, panel)
	}
}

func TestTheRequestTakesTheBrowsersLanguage(t *testing.T) {
	c := client(t, request.Panel())
	admin := c.Create(factories.User)
	c.ActingAs(&admin).WithHeader("Accept-Language", "es-MX,es;q=0.9").Get("/admin").AssertOK().AssertProp("panel.locale", "es")
	c.ActingAs(&admin).Get("/admin").AssertOK().AssertProp("panel.locale", "en")
}

func TestAMembersChoiceIsSavedWithTheirSettings(t *testing.T) {
	c := client(t, choice.Panel())
	admin := c.Create(factories.User)
	c.ActingAs(&admin).Client.From("/admin").WithoutRedirects().PutJSON("/admin/locale", map[string]string{"locale": "es"}).AssertRedirect("/admin")
	saved, err := model.Find[models.User](c.Context(), admin.ID)
	if err != nil {
		t.Fatal(err)
	}
	if saved.Locale == nil || *saved.Locale != "es" {
		t.Fatalf("the member's locale is %v", saved.Locale)
	}
	c.ActingAs(&saved).Get("/admin").AssertOK().AssertProp("panel.locale", "es")
}

func TestTheBootRefusesMissingMessages(t *testing.T) {
	panel := func() *halogen.Panel[models.User] {
		return halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New())
	}
	partial := i18n.NewCatalog("shop", catalog.ShopTextInStock, catalog.ShopTextLowStock).
		Messages("en", []byte(`{"in_stock": "In stock", "low_stock": ":count left"}`)).
		Messages("es", []byte(`{"in_stock": "En existencias"}`))
	for _, tc := range []struct {
		panel *halogen.Panel[models.User]
		want  string
	}{
		{panel().Translations("es", []byte(`{"resources.creado": "Creado."}`)), "resources.creado"},
		{panel().Locale("es"), "es"},
		{panel().Translations("es", []byte(`{"resources.created": "Creado."}`)).Locale("es").Locales("en", "fr"), "fr"},
		{panel().Translations("es", []byte(`{"resources.created": "Creado."}`)).Locales("en", "es").Catalog(partial), "lack"},
	} {
		err := tc.panel.Check()
		if err == nil || !strings.Contains(err.Error(), tc.want) {
			t.Errorf("the boot error %v doesn't say %q", err, tc.want)
		}
		t.Log(err)
	}
}
