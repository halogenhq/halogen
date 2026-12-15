package halogen

import (
	"context"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/internal/bind"
)

func TestAnImportColumnReadsItsFieldsCatalogLabelInEachRequest(t *testing.T) {
	type reader struct {
		ID    int64  `json:"id"`
		Name  string `json:"name"`
		Email string `json:"email"`
	}
	catalog := i18n.NewCatalog("forge", "name").
		Messages("en", []byte(`{"name": "Full name"}`)).
		Messages("vi", []byte(`{"name": "Họ và tên"}`))
	probe, p := bind.NewProbe[reader]()
	bound, err := form.New(
		form.NewTextInput(&p.Name).Label(catalog.Label("name")),
		form.NewTextInput(&p.Email),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	readers := NewResource[reader, storyUser]().Import(func(r *reader) *imports.Importer {
		return imports.New(imports.NewColumn(&r.Name), imports.NewColumn(&r.Email))
	})
	if problems := readers.bootTransfers(probe, p, bound); len(problems) > 0 {
		t.Fatal(problems)
	}
	for locale, want := range map[string]string{"en": "Full name", "vi": "Họ và tên"} {
		ctx := i18n.WithLocale(context.Background(), locale)
		if got := readers.imports.Columns[0].Label.Message(ctx); got != want {
			t.Errorf("the name's column in %s is %q", locale, got)
		}
		if got := readers.imports.Columns[1].Label.Message(ctx); got != "Email" {
			t.Errorf("the email's column in %s is %q", locale, got)
		}
	}
}
