package i18n_test

import (
	"context"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen/i18n"
)

func translator(t *testing.T) *i18n.Translator {
	t.Helper()
	translator, err := i18n.NewTranslator()
	if err != nil {
		t.Fatal(err)
	}

	return translator
}

func vietnamese(t *testing.T) *i18n.Translator {
	t.Helper()
	translator := translator(t)
	if err := translator.Add("vi", []byte(`{"resources.created": "Đã tạo.", "table.pagination.results.other": ":count"}`)); err != nil {
		t.Fatal(err)
	}

	return translator
}

func TestAMessageIsTheLocalesThenEnglishs(t *testing.T) {
	translator := vietnamese(t)
	for _, c := range []struct{ locale, key, want string }{
		{"vi", "resources.created", "Đã tạo."},
		{"vi", "resources.saved", "Saved."},
		{"en", "resources.created", "Created."},
		{"vi", "no.such.key", "no.such.key"},
	} {
		if got := translator.Message(c.locale, c.key); got != c.want {
			t.Errorf("%s's %s is %q, not %q", c.locale, c.key, got, c.want)
		}
	}
}

func TestRewordingEnglishRewordsEveryLocaleThatFallsBackToIt(t *testing.T) {
	translator := vietnamese(t)
	if err := translator.Add("en", []byte(`{"resources.saved": "Kept."}`)); err != nil {
		t.Fatal(err)
	}
	for _, locale := range []string{"en", "vi"} {
		if got := translator.Message(locale, "resources.saved"); got != "Kept." {
			t.Errorf("%s's message is %q", locale, got)
		}
	}
}

func TestATagNegotiatesItsOwnCatalogOrItsLanguages(t *testing.T) {
	translator := vietnamese(t)
	if err := translator.Add("pt_BR", []byte(`{}`)); err != nil {
		t.Fatal(err)
	}
	for requested, want := range map[string]string{"vi-VN": "vi", "VI": "vi", "pt-br": "pt-BR", "pt_BR": "pt-BR", " vi ": "vi"} {
		if got, ok := translator.Negotiate(requested); !ok || got != want {
			t.Errorf("%q negotiates %q, not %q", requested, got, want)
		}
	}
	for _, requested := range []string{"fr-FR", ""} {
		if got, ok := translator.Negotiate(requested); ok {
			t.Errorf("%q negotiates %q", requested, got)
		}
	}
}

func TestAPanelLocaleWithoutMessagesFails(t *testing.T) {
	translator := vietnamese(t)
	if tag, err := translator.PanelLocale("vi-VN"); err != nil || tag != "vi" {
		t.Errorf("vi-VN is %q, %v", tag, err)
	}
	_, err := translator.PanelLocale("fr")
	if err == nil || err.Error() != `the panel's locale "fr" has no messages: add them with Translations("fr", ...)` {
		t.Errorf("the error is %v", err)
	}
}

func TestACatalogIsTheLocalesMessagesOverEnglishs(t *testing.T) {
	catalog := vietnamese(t).Catalog("vi")
	if catalog["resources.created"] != "Đã tạo." || catalog["resources.saved"] != "Saved." || catalog["layout.direction"] != "ltr" {
		t.Errorf("the catalog holds %q, %q and %q", catalog["resources.created"], catalog["resources.saved"], catalog["layout.direction"])
	}
	if len(catalog) != len(translator(t).Catalog("en")) {
		t.Error("the catalog has keys that en lacks")
	}
}

func TestTranslationsRefuseAMisspeltKey(t *testing.T) {
	err := translator(t).Add("vi", []byte(`{"resources.creatd": "Đã tạo.", "actions.delet": "Xoá"}`))
	if err == nil || err.Error() != `the vi translations name messages that Halogen doesn't have: "actions.delet", "resources.creatd"` {
		t.Errorf("the error is %v", err)
	}
}

func TestTranslationsTakeEveryPluralFormOfAPluralMessage(t *testing.T) {
	if err := translator(t).Add("ar", []byte(`{"table.pagination.results.few": ":count", "layout.direction": "rtl"}`)); err != nil {
		t.Error(err)
	}
}

func TestAPluralMessagesFormFollowsItsCount(t *testing.T) {
	translator := translator(t)
	if err := translator.Add("vi", []byte(`{"imports.completed.body.other": ":count dòng đã được nhập."}`)); err != nil {
		t.Fatal(err)
	}
	key := "imports.completed.body"
	for _, c := range []struct {
		locale string
		count  int
		want   string
	}{
		{"en", 1, ":count row imported."},
		{"en", 2, ":count rows imported."},
		{"en", 0, ":count rows imported."},
		{"vi", 1, ":count dòng đã được nhập."},
		{"vi", 3, ":count dòng đã được nhập."},
	} {
		if got := translator.Choice(c.locale, key, c.count); got != c.want {
			t.Errorf("%s's %d is %q, not %q", c.locale, c.count, got, c.want)
		}
	}
	if got := translator.Choice("vi", "exports.completed.body", 1); got != ":count row exported." {
		t.Errorf("a form that vi lacks is %q", got)
	}
}

func TestTranslationsAreAnObjectOfStrings(t *testing.T) {
	for _, catalog := range []string{`[]`, `{"resources.created": 1}`, `not json`} {
		err := translator(t).Add("vi", []byte(catalog))
		if err == nil || !strings.HasPrefix(err.Error(), "the vi translations aren't a JSON object of messages: ") {
			t.Errorf("%s: the error is %v", catalog, err)
		}
	}
}

func TestTranslationsNameALanguageTag(t *testing.T) {
	for _, locale := range []string{"v i", "", "vi-", "vi.VN"} {
		err := translator(t).Add(locale, []byte(`{}`))
		if err == nil || err.Error() != strconv.Quote(locale)+` isn't a language tag, such as "vi" or "pt-BR"` {
			t.Errorf("%q: the error is %v", locale, err)
		}
	}
}

func TestPlaceholdersAreReplacedInOnePass(t *testing.T) {
	got := i18n.Replace("Deleted :deleted, skipped :skipped: :unknown at 10:30.", map[string]string{"deleted": "4", "skipped": ":deleted"})
	if want := "Deleted 4, skipped :deleted: :unknown at 10:30."; got != want {
		t.Errorf("the message is %q, not %q", got, want)
	}
	if got := i18n.Replace("Page :page of :pages", map[string]string{"page": "1", "pages": "3"}); got != "Page 1 of 3" {
		t.Errorf("the message is %q", got)
	}
}

func TestOutsideARequestTheLocaleIsEnglishAndTheZoneUTC(t *testing.T) {
	ctx := context.Background()
	if i18n.Locale(ctx) != "en" || i18n.FormattingLocale(ctx) != "en" || i18n.Timezone(ctx) != time.UTC {
		t.Errorf("the context is in %s, %s and %s", i18n.Locale(ctx), i18n.FormattingLocale(ctx), i18n.Timezone(ctx))
	}
}

func TestAContextKeepsItsLocaleZoneAndFormattingLocale(t *testing.T) {
	zone, err := i18n.LoadZone("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	ctx := i18n.WithTimezone(i18n.WithLocale(context.Background(), "vi"), zone)
	if i18n.Locale(ctx) != "vi" || i18n.FormattingLocale(ctx) != "vi" || i18n.Timezone(ctx).String() != "Asia/Ho_Chi_Minh" {
		t.Errorf("the context is in %s, %s and %s", i18n.Locale(ctx), i18n.FormattingLocale(ctx), i18n.Timezone(ctx))
	}
	if got := i18n.FormattingLocale(i18n.WithFormattingLocale(ctx, "en-GB")); got != "en-GB" {
		t.Errorf("the formatting locale is %s", got)
	}
}

func TestAZoneIsOneOfTheIANADatabase(t *testing.T) {
	if _, err := i18n.LoadZone("Asia/Ho_Chi_Minh"); err != nil {
		t.Error(err)
	}
	for _, name := range []string{"Mars/Olympus", "", "Local"} {
		_, err := i18n.LoadZone(name)
		if err == nil || !strings.HasPrefix(err.Error(), strconv.Quote(name)+` isn't a time zone of the IANA database, such as "Asia/Ho_Chi_Minh": `) {
			t.Errorf("%q: the error is %v", name, err)
		}
	}
}

func TestATagIsALanguageAndItsSubtags(t *testing.T) {
	for _, tag := range []string{"vi", "vi-VN", "en-GB", "pt-BR", "zh-Hant-TW", "de-CH-1996", "fil", "es-419", "th-TH-u-nu-thai", "VI"} {
		if err := i18n.CheckTag(tag); err != nil {
			t.Error(err)
		}
	}
	for _, tag := range []string{"", "v", "vi_VN", "vi-", "-VN", "vi-VN-toolongsubtag", "v1", "vi VN", "en-a", "en-abc", "en-US-US", "en-u", "en-x", "x-private"} {
		if err := i18n.CheckTag(tag); err == nil {
			t.Errorf("%q is a tag", tag)
		}
	}
	if err := i18n.CheckTag("vi_VN"); err == nil || err.Error() != `"vi_VN" isn't a BCP 47 language tag, such as "vi" or "vi-VN"` {
		t.Errorf("the error is %v", err)
	}
}

// TestTheCatalogHasEveryKeyThatHalogenLooksUp holds every literal of the
// module's code in one of the catalog's namespaces, such as
// resources.created, to a message of en: the catalog is the renderer's too,
// and each backend checks the keys it looks up against it.
func TestTheCatalogHasEveryKeyThatHalogenLooksUp(t *testing.T) {
	english := translator(t).Catalog("en")
	var namespaces []string
	for key := range english {
		namespace, _, _ := strings.Cut(key, ".")
		namespaces = append(namespaces, namespace)
	}
	isKey := func(literal string) bool {
		namespace, _, _ := strings.Cut(literal, ".")
		return strings.Contains(literal, ".") && !strings.HasSuffix(literal, ".json") && slices.Contains(namespaces, namespace) &&
			!slices.ContainsFunc(strings.Split(literal, "."), func(part string) bool {
				return part == "" || strings.ContainsFunc(part, func(c rune) bool {
					return (c < 'a' || c > 'z') && (c < '0' || c > '9') && c != '_'
				})
			})
	}
	isKnown := func(key string) bool {
		if _, ok := english[key]; ok {
			return true
		}
		if _, ok := english[key+".other"]; ok {
			return true
		}
		base, category := key[:strings.LastIndex(key, ".")], key[strings.LastIndex(key, ".")+1:]
		_, ok := english[base+".other"]

		return ok && slices.Contains([]string{"zero", "one", "two", "few", "many", "other"}, category)
	}
	var missing []string
	looked := 0
	root := ".."
	err := filepath.WalkDir(root, func(path string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() {
			if name := entry.Name(); path != root && (name == "examples" || name == "tools" || name == "testdata") {
				return filepath.SkipDir
			}
			return nil
		}
		if filepath.Ext(path) != ".go" || strings.HasSuffix(path, "_test.go") {
			return nil
		}
		file, err := parser.ParseFile(token.NewFileSet(), path, nil, parser.SkipObjectResolution)
		if err != nil {
			return err
		}
		var visit func(node ast.Node) bool
		visit = func(node ast.Node) bool {
			// A route's name, as oauth.token, reads like a key.
			if call, ok := node.(*ast.CallExpr); ok {
				if method, ok := call.Fun.(*ast.SelectorExpr); ok && method.Sel.Name == "Name" {
					ast.Inspect(method.X, visit)
					return false
				}
			}
			literal, ok := node.(*ast.BasicLit)
			if !ok || literal.Kind != token.STRING {
				return true
			}
			value, err := strconv.Unquote(literal.Value)
			if err != nil || !isKey(value) {
				return true
			}
			looked++
			if !isKnown(value) {
				missing = append(missing, path+": "+value)
			}
			return true
		}
		ast.Inspect(file, visit)
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
	if looked == 0 {
		t.Fatal("the module's code looks up no key")
	}
	if len(missing) > 0 {
		t.Errorf("no message in the en catalog for:\n%s", strings.Join(missing, "\n"))
	}
}

func TestCheckCurrencyTakesThreeLettersInAnyCase(t *testing.T) {
	for given, want := range map[string]string{"VND": "VND", "vnd": "VND", "eUr": "EUR"} {
		if code, err := i18n.CheckCurrency(given); err != nil || code != want {
			t.Errorf("CheckCurrency(%q) = %q, %v, not %q", given, code, err, want)
		}
	}
	for _, given := range []string{"", "EU", "EURO", "E1R", "đồng"} {
		if _, err := i18n.CheckCurrency(given); err == nil {
			t.Errorf("CheckCurrency(%q) takes it", given)
		}
	}
}
