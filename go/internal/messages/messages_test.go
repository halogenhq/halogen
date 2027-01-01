package messages_test

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
)

func translator(t *testing.T) *messages.Translator {
	t.Helper()
	translator, err := messages.New()
	if err != nil {
		t.Fatal(err)
	}

	return translator
}

func TestAMessageIsTheLocalesThenEnglishs(t *testing.T) {
	translator := translator(t)
	for _, c := range []struct{ locale, key, want string }{
		{"vi", "resources.created", "Đã tạo"},
		{"vi", "resources.saved", "Đã lưu"},
		{"es", "resources.saved", "Saved"},
		{"en", "resources.created", "Created"},
		{"vi", "no.such.key", "no.such.key"},
	} {
		if got := translator.Message(langtest.Words{}.In(t, c.locale), c.key); got != c.want {
			t.Errorf("%s's %s is %q, not %q", c.locale, c.key, got, c.want)
		}
	}
}

func TestRewordingEnglishRewordsEveryLocaleThatFallsBackToIt(t *testing.T) {
	translator := translator(t)
	if err := translator.Add("es", []byte(`{}`)); err != nil {
		t.Fatal(err)
	}
	if err := translator.Add("en", []byte(`{"resources.saved": "Kept."}`)); err != nil {
		t.Fatal(err)
	}
	for _, locale := range []string{"en", "es"} {
		if got := translator.Message(langtest.Words{}.In(t, locale), "resources.saved"); got != "Kept." {
			t.Errorf("%s's message is %q", locale, got)
		}
	}
}

func TestATagNegotiatesItsOwnCatalogOrItsLanguages(t *testing.T) {
	translator := translator(t)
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

func TestALanguageHasTheMessagesOfItsTranslationsOrOfTheLangFiles(t *testing.T) {
	translator := translator(t)
	translator.Declare("fr")
	if translator.HasMessages(langtest.Words{}.In(t, "en"), "fr") {
		t.Error("a language without messages has some")
	}
	french := lang.WithLocale(laraveltest.New(t, laravel.Options{Translations: fstest.MapFS{
		"fr.json": {Data: []byte(`{"Saved": "Enregistré.", ":count rows imported.": {"one": ":count ligne importée.", "other": ":count lignes importées."}}`)},
	}}).Context(), "fr")
	if !translator.HasMessages(french, "fr") {
		t.Error("a language of the lang files has no messages")
	}
	if got := translator.Message(french, "resources.saved"); got != "Enregistré." {
		t.Errorf("the message reads %q", got)
	}
	// French counts none as one.
	if got := translator.Choice(french, "imports.completed.body", 0); got != ":count ligne importée." {
		t.Errorf("the counted message reads %q", got)
	}
	catalog := translator.Catalog(french)
	if catalog["resources.saved"] != "Enregistré." || catalog["imports.completed.body.one"] != ":count ligne importée." || catalog["imports.completed.body.other"] != ":count lignes importées." || catalog["resources.created"] != "Created" {
		t.Errorf("the renderer's messages are %q, %q, %q and %q", catalog["resources.saved"], catalog["imports.completed.body.one"], catalog["imports.completed.body.other"], catalog["resources.created"])
	}
}

func TestATranslationThatLostAPlaceholderIsNamed(t *testing.T) {
	translator := translator(t)
	ctx := langtest.Words{}.In(t, "en")
	if found := translator.Misfilled(ctx); len(found) != 0 {
		t.Errorf("the messages that Halogen ships lost %q", found)
	}
	if err := translator.Add("es", []byte(`{
		"layout.back": "Volver a :titulo",
		"layout.environment": "Entorno: :name",
		"controls.results.one": "Un resultado",
		"controls.results.many": "Muchos resultados",
		"validation.unique": ":Attribute ya existe.",
		"validation.attributes.name": "nombre"
	}`)); err != nil {
		t.Fatal(err)
	}
	want := []string{
		"The `es` translation of \":count results\" lacks `:count`: \"Muchos resultados\".",
		"The `es` translation of \"Back to :title\" lacks `:title`: \"Volver a :titulo\".",
	}
	if found := translator.Misfilled(ctx); !slices.Equal(found, want) {
		t.Errorf("the translations that lost a placeholder are %q", found)
	}
}

func TestAHostRewordsOneVietnameseMessageAndKeepsTheRest(t *testing.T) {
	tr := translator(t)
	if got := tr.Locales(); !slices.Equal(got, []string{"en", "vi"}) {
		t.Errorf("the built-in catalogs are %v", got)
	}
	if err := tr.Add("vi", []byte(`{"resources.created": "Đã thêm."}`)); err != nil {
		t.Fatal(err)
	}
	ctx := langtest.Words{"Created": "Đã tạo mới."}.In(t, "vi")
	if got := tr.Message(ctx, "resources.created"); got != "Đã thêm." {
		t.Errorf("the server reads %q", got)
	}
	if got := tr.Label("resources.saved").Message(ctx); got != "Đã lưu" {
		t.Errorf("the label reads %q", got)
	}
	catalog := tr.Catalog(ctx)
	if catalog["resources.created"] != "Đã thêm." || catalog["resources.saved"] != "Đã lưu" || catalog["layout.direction"] != "ltr" {
		t.Errorf("the catalog holds %q, %q and %q", catalog["resources.created"], catalog["resources.saved"], catalog["layout.direction"])
	}
	if len(catalog) != len(tr.Catalog(langtest.Words{}.In(t, "en"))) {
		t.Error("the catalog has keys that en lacks")
	}
}

func TestTranslationsRefuseAMisspeltKey(t *testing.T) {
	err := translator(t).Add("vi", []byte(`{"resources.creatd": "Đã tạo", "actions.delet": "Xoá"}`))
	if err == nil || err.Error() != `the vi translations name messages that Halogen doesn't have, so correct or remove them: "actions.delet", "resources.creatd"` {
		t.Errorf("the error is %v", err)
	}
}

func TestTranslationsWordTheApplicationsOwnEvents(t *testing.T) {
	tr := translator(t)
	if err := tr.Add("vi", []byte(`{"activity.event.reindexed": "Đã lập chỉ mục lại"}`)); err != nil {
		t.Fatal(err)
	}
	if label, ok := tr.Lookup(langtest.Words{}.In(t, "vi"), messages.ActivityEvent+"reindexed"); !ok || label != "Đã lập chỉ mục lại" {
		t.Errorf("the event reads %q", label)
	}
	if label, ok := tr.Lookup(t.Context(), messages.ActivityEvent+"reindexed"); ok {
		t.Errorf("an event that only vi words reads %q in en", label)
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
		if got := translator.Choice(langtest.Words{}.In(t, c.locale), key, c.count); got != c.want {
			t.Errorf("%s's %d is %q, not %q", c.locale, c.count, got, c.want)
		}
	}
	if got := translator.Choice(langtest.Words{}.In(t, "vi"), "exports.completed.body", 1); got != "Đã xuất :count dòng" {
		t.Errorf("the Vietnamese form is %q", got)
	}
	if got := translator.Choice(langtest.Words{}.In(t, "es"), "exports.completed.body", 1); got != ":count row exported" {
		t.Errorf("a form that es lacks is %q", got)
	}
}

func TestAPluralMessagesFormIsTheOneThatTheLocalesCLDRRulesGiveItsCount(t *testing.T) {
	translator := translator(t)
	forms := `{"imports.completed.body.one": "one", "imports.completed.body.few": "few", "imports.completed.body.many": "many", "imports.completed.body.other": "other"}`
	if err := translator.Add("ru", []byte(forms)); err != nil {
		t.Fatal(err)
	}
	for count, want := range map[int]string{1: "one", 21: "one", 3: "few", 24: "few", 5: "many", 11: "many", 0: "many"} {
		if got := translator.Choice(langtest.Words{}.In(t, "ru"), "imports.completed.body", count); got != want {
			t.Errorf("ru's %d is %q, not %q", count, got, want)
		}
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

// TestTheCatalogHasEveryKeyThatHalogenLooksUp holds every literal of the
// module's code in one of the catalog's namespaces, such as
// resources.created, to a message of en: the catalog is the renderer's too,
// and each backend checks the keys it looks up against it.
func TestTheCatalogHasEveryKeyThatHalogenLooksUp(t *testing.T) {
	english := translator(t).Catalog(t.Context())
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
	root := filepath.Join("..", "..")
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
				if method, ok := call.Fun.(*ast.SelectorExpr); ok && (method.Sel.Name == "Name" || method.Sel.Name == "routeName") {
					ast.Inspect(method.X, visit)
					return false
				}
			}
			literal, ok := node.(*ast.BasicLit)
			if !ok || literal.Kind != token.STRING {
				return true
			}
			value, err := strconv.Unquote(literal.Value)
			// The attribute map's prefix heads the host's keys, which Halogen's catalog doesn't hold.
			if err != nil || !isKey(value) || value == localize.AttributesPrefix {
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

func TestWordsReadInEnglishAtBootWithTheLabelThatARequestReads(t *testing.T) {
	calendar := langtest.Words{"Calendar": "Lịch"}
	if words, label := messages.WordsOf(""); words != "" || label != nil {
		t.Errorf("WordsOf of nothing = %q, %v, want no label", words, label)
	}
	words, label := messages.WordsOf("Calendar")
	if words != "Calendar" || label == nil {
		t.Fatalf("WordsOf = %q, %v, want the words and their label", words, label)
	}
	if got := label.Message(calendar.In(t, "vi")); got != "Lịch" {
		t.Errorf("the label reads %q in vi", got)
	}
}
