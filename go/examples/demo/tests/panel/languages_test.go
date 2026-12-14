// Package panel tests The Forge's panel in Go: a Hanoi newsroom's panel,
// which speaks the staff member's language, or else the browser's, with the
// demo's Vietnamese messages, and shows times on Hanoi's clock, or on that of
// a staff member who works away from it (admin/panel.go). It also tests the
// security trail's events and the Redirects plugin, and holds fixtures of
// plugins that the magazine places nowhere.
package panel

import (
	"bytes"
	"encoding/json/v2"
	"os"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/lang"

	"demo/models"
	"demo/tests"
)

const (
	// vietnamese is the Accept-Language header of a browser in Vietnamese.
	vietnamese = "vi-VN,vi;q=0.9,en;q=0.8"
	// list is the sections' list, where a create in its modal goes back to.
	list = "/admin/forge/categories"
)

func TestAStaffMembersLanguageWordsTheToasts(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	section := func(name, slug string) map[string]any { return map[string]any{"name": name, "slug": slug} }

	// Minh Nguyen, the editor, reads Vietnamese.
	actAs(client.Client.NewBrowser(), "editor").
		WithHeader("Referer", list).
		PostJSON("/admin/forge/categories", section("Tin tức", "tin-tuc")).
		AssertFlash("toasts.0.title", "Đã tạo category")

	// Linh Tran, the admin, reads English, whatever the browser's language.
	actAs(client.Client.NewBrowser(), "admin").
		WithHeader("Accept-Language", vietnamese).
		WithHeader("Referer", list).
		PostJSON("/admin/forge/categories", section("Reviews", "reviews")).
		AssertFlash("toasts.0.title", "Category created")
}

func TestAPageSharesItsLocaleAndCatalog(t *testing.T) {
	client := tests.New(t)
	actAs := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	page := actAs(client.Client.NewBrowser(), "editor").Get("/admin/forge/categories").AssertOK().
		AssertProp("panel.locale", "vi").
		AssertProp("panel.formattingLocale", "vi")
	translations := page.Prop[map[string]string]("translations")
	if translations["resources.created"] != "Đã tạo." {
		t.Errorf("the editor's catalog words resources.created %q", translations["resources.created"])
	}

	actAs(client.Client.NewBrowser(), "admin").
		WithHeader("Accept-Language", vietnamese).
		Get("/admin/forge/categories").
		AssertProp("panel.locale", "en")
}

func TestAGuestGetsTheBrowsersLanguage(t *testing.T) {
	client := tests.New(t)
	for header, want := range map[string]string{vietnamese: "vi", "fr-FR": "en", "": "en"} {
		page := client.WithHeader("Accept-Language", header).Get("/admin/login").AssertOK()
		if !strings.Contains(page.Body, `<html lang="`+want+`" dir="ltr"`) {
			t.Errorf("a browser in %q reads the login page in another language than %s", header, want)
		}
	}

	client.WithHeader("Accept-Language", "vi").
		PostJSON("/admin/login", map[string]any{"email": "editor@example.com", "password": "wrong"}).
		AssertUnprocessable().
		AssertInvalidMessage("email", "Thông tin đăng nhập không khớp với dữ liệu của chúng tôi.")
}

// Vietnamese counts with other alone, so a message's one form needs none.
func TestTheVietnameseCatalogWordsEveryMessageOfHalogens(t *testing.T) {
	read := func(catalog []byte) map[string]string {
		var messages map[string]string
		if err := json.Unmarshal(catalog, &messages); err != nil {
			t.Fatal(err)
		}
		return messages
	}
	file, err := os.ReadFile("../../resources/lang/halogen/vi.json")
	if err != nil {
		t.Fatal(err)
	}
	english, vietnamese := read(lang.English()), read(file)
	var missing []string
	for key := range english {
		base, plural := strings.CutSuffix(key, ".one")
		if _, ok := vietnamese[key]; !ok && (!plural || vietnamese[base+".other"] == "") {
			missing = append(missing, key)
		}
	}
	slices.Sort(missing)
	if len(missing) > 0 {
		t.Errorf("resources/lang/halogen/vi.json lacks %q", missing)
	}
}

// The Rust edition's catalog is the one that both Forges speak, so a key
// that it gains reaches The Forge in Go in the same change.
func TestTheVietnameseCatalogIsTheRustEditions(t *testing.T) {
	ours, err := os.ReadFile("../../resources/lang/halogen/vi.json")
	if err != nil {
		t.Fatal(err)
	}
	theirs, err := os.ReadFile("../../../../../rust/examples/demo/resources/lang/halogen/vi.json")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(ours, theirs) {
		t.Error("resources/lang/halogen/vi.json isn't the Rust edition's: copy rust/examples/demo/resources/lang/halogen/vi.json over it")
	}
}
