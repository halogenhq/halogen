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
	section := func(name, slug string) map[string]any { return map[string]any{"name": name, "slug": slug} }

	// Minh Nguyen, the editor, reads Vietnamese.
	tests.As(t, client, models.RoleEditor).
		WithHeader("Referer", list).
		PostJSON("/admin/forge/categories", section("Tin tức", "tin-tuc")).
		AssertFlash("toasts.0.title", "Đã tạo chuyên mục")

	// Linh Tran, the admin, reads English, whatever the browser's language.
	tests.As(t, client, models.RoleAdmin).
		WithHeader("Accept-Language", vietnamese).
		WithHeader("Referer", list).
		PostJSON("/admin/forge/categories", section("Reviews", "reviews")).
		AssertFlash("toasts.0.title", "Category created")
}

func TestAPageNamesItsLocaleAndTheModuleOfItsMessages(t *testing.T) {
	client := tests.New(t)

	page := tests.As(t, client, models.RoleEditor).Get("/admin/forge/categories").AssertOK().
		AssertProp("panel.locale", "vi").
		AssertProp("panel.formattingLocale", "vi")
	// Anyone loads it, and the browser keeps it until a message changes its
	// hash.
	module := client.Get(page.Prop[string]("panel.catalogUrl")).AssertOK().
		AssertHeader("Cache-Control", "public, max-age=31536000, immutable")
	if want := `"resources.created":"Đã tạo."`; !strings.Contains(module.Body, want) {
		t.Errorf("the editor's messages don't hold %s:\n%s", want, module.Body)
	}

	tests.As(t, client, models.RoleAdmin).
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
	read := func(path string) map[string]string {
		catalog, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		var messages map[string]string
		if err := json.Unmarshal(catalog, &messages); err != nil {
			t.Fatal(err)
		}
		return messages
	}
	english, vietnamese := read("../../../../../packages/core/lang/en.json"), read("../../resources/lang/halogen/vi.json")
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
