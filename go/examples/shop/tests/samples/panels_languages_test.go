package samples

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	arabic "shop/docs/panels/languages/arabic"
	catalog "shop/docs/panels/languages/catalog"
	choice "shop/docs/panels/languages/choice"
	columns "shop/docs/panels/languages/columns"
	english "shop/docs/panels/languages/english"
	request "shop/docs/panels/languages/request"
	spanish "shop/docs/panels/languages/spanish"
	"shop/models"
	"shop/policies"
)

func TestTheLanguagePanelsBoot(t *testing.T) {
	for _, panel := range []*halogen.Panel[models.User]{spanish.Panel(), arabic.Panel(), english.Panel(), request.Panel(), choice.Panel(), columns.Panel()} {
		halogentest.AssertPanelBoots(t, panel)
	}
}

func TestTheColumnsReadTheirSpanishNames(t *testing.T) {
	c := client(t, admin.ForProducts(columns.Panel()).Resources(admin.Products(), admin.Categories(), admin.Tags()))
	staff := c.Create(factories.User)
	form := halogentest.ReadFormPage(t, c.ActingAs(&staff).Get("/admin/products/create").AssertOK())
	// The map's names, with their first letter in upper case, and a column that it leaves out in English.
	for name, want := range map[string]string{"name": "Nombre", "price": "Precio", "stock": "Existencias", "slug": "Slug"} {
		if label := form.Field(name)["label"]; label != want {
			t.Errorf("the %s field reads %v, not %q", name, label, want)
		}
	}
	c.ActingAs(&staff).PostJSON("/admin/products", map[string]any{"name": ""}).AssertUnprocessable().AssertInvalidMessage("name", "nombre")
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
	saved := c.Find[models.User](admin.ID)
	if saved.Locale == nil || *saved.Locale != "es" {
		t.Fatalf("the member's locale is %v", saved.Locale)
	}
	c.ActingAs(&saved).Get("/admin").AssertOK().AssertProp("panel.locale", "es")
}

func TestTheBootRefusesMissingMessages(t *testing.T) {
	panel := func() *halogen.Panel[models.User] {
		return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New())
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
