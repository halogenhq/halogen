package halogen_test

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// Sold out is for the user, and the order is for the developer who reads the log.
var errSoldOut = fmt.Errorf("reserving stock for order 42: %w", web.Errorf(http.StatusConflict, "Sold out"))

type reserve struct{ failure error }

func (reserve) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d
}

func (reserve) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (r reserve) Handle(context.Context, *clipping, *staffer, struct{}) (*action.Result, error) {
	return nil, r.failure
}

func TestAnActionsErrorTellsTheUserWhatItsAuthorWroteForThem(t *testing.T) {
	failing := func(failure error) *laraveltest.Client {
		store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hue.png"}}}, versions: map[string]string{"hue.png": "1"}}
		renderer := halogentest.NewFixtureRenderer()
		panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
			Renderer(renderer).
			Resources(clippingResource(store).WithoutViewPage().WithoutCreatePage().
				RecordActions(action.NewEditAction(), action.NewRecordAction(reserve{failure})).EditHeaderActions())

		return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}}, laraveltest.Env(map[string]string{"APP_DEBUG": "false"}))
	}
	const run = "/admin/clippings/hue.png/actions/reserve"

	conflict := failing(errSoldOut).ActingAs(&staffer{ID: 1}).From("/admin/clippings").PostJSON(run, map[string]any{}).AssertOK()
	halogentest.AssertNotified(t, conflict, schema.StatusDanger, "Sold out")

	failed := failing(errors.New("the stock_levels table is locked")).ActingAs(&staffer{ID: 1}).From("/admin/clippings").PostJSON(run, map[string]any{})
	failed.AssertStatus(http.StatusInternalServerError)
	if body := failed.Body; strings.Contains(body, "stock_levels") {
		t.Errorf("the answer tells the server's error: %s", body)
	}
}

func TestAFailedRowTellsTheUserWhatItsErrorsAuthorWroteForThem(t *testing.T) {
	books := halogen.NewResource[book, user]().
		Policy(open[book]()).
		Form(func(b *book) *form.Form { return form.New(form.NewTextInput(&b.Title).Required()) }).
		Table(func(b *book) *table.Table { return table.New(table.NewTextColumn(&b.Title)) }).
		Import(func(b *book) *imports.Importer { return imports.New(imports.NewColumn(&b.Title)) }).
		BeforeCreate(func(context.Context) error { return errSoldOut })
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", everyone).Renderer(renderer).Resources(books)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}}, laraveltest.Env(map[string]string{"APP_DEBUG": "false"}))

	outcome, err := halogentest.ImportRow(t, client.Context(), "admin", "", "books", &user{ID: 1}, [][2]string{{"Title", "Go"}}, nil)
	if want := halogentest.ImportOutcomeFailed("Sold out"); err != nil || outcome != want {
		t.Errorf("the row is %v, %v, want %v", outcome, err, want)
	}
}
