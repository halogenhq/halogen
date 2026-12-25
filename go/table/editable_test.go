package table_test

import (
	"context"
	"net/netip"
	"slices"
	"strings"
	"testing"
	"uuid"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func TestAnEditableColumnRefusesAColumnItCantWrite(t *testing.T) {
	_, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewToggleColumn(&s.Title),
			table.NewSelectColumn(&s.Status),
			table.NewSelectColumn(&s.Fee).Options(form.Option("1", "One")),
			table.NewSelectColumn(&s.WriterID).Options(form.Option("1", "Ada"), form.Option("1", "Linus")),
			table.NewTextInputColumn(&s.Words).Email(),
			table.NewTextInputColumn(&s.Palette),
			table.NewCheckboxColumn(&s.Featured).DisabledFunc(func(*writer) bool { return true }),
		)
	})
	for _, problem := range []string{
		"the title column switches a bool, which its column, whose type is string, isn't",
		"the status select column offers no options: set them with Options or EnumOptions",
		"the fee select column chooses text or an integer",
		`the writer_id select column has two options with the value "1": keep one`,
		"the words input column holds a number, which Email doesn't apply to",
		"the palette input column writes text, a number, a UUID or an IP address",
		"the featured column's DisabledFunc takes a *writer, but the table lists story",
	} {
		if err == nil || !strings.Contains(err.Error(), problem) {
			t.Errorf("the table binds without %q: %v", problem, err)
		}
	}
}

func TestAnEditableColumnSendsWhatItWritesAndWhichCellsAreReadOnly(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.Title),
			table.NewSelectColumn(&s.WriterID).
				Label("Writer").
				Options(form.Option("1", "Ada"), form.Option("2", "Linus"), form.Option("3", "Grace")).
				DisabledOptionsFunc(func(_ context.Context, value string) bool { return value == "3" }),
			table.NewToggleColumn(&s.Featured).DisabledFunc(func(s *story) bool { return s.Status == "archived" }),
			table.NewTextInputColumn(&s.Fee).Step(0.01).Prefix("$"),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	writer := bound.Editable["writer_id"]
	if !writer.Choice || !writer.Clears || strings.Join(writer.Options, ",") != "1,2,3" || !slices.Equal(writer.DisabledOptions(t.Context()), []string{"3"}) || writer.Label != "Writer" {
		t.Errorf("the writer column writes %+v", writer)
	}
	shown, err := bind.AdjustTable(t.Context(), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	if got := string(shown.Columns[1].Props["disabledOptions"]); got != `["3"]` {
		t.Errorf("the writer column disables %s", got)
	}
	featured := bound.Editable["featured"]
	if featured.Disabled == nil || !featured.Disabled(&story{Status: "archived"}) || featured.Disabled(&story{Status: "draft"}) {
		t.Error("the featured column's cells aren't read-only on an archived story alone")
	}
	cells := map[string]func(context.Context, any) (*schema.CellState, error){}
	for _, cell := range bound.Cells {
		cells[cell.Name] = cell.State
	}
	if state, err := cells["featured"](t.Context(), &story{Status: "archived"}); err != nil || state == nil || state.Disabled == nil || !*state.Disabled {
		t.Errorf("an archived story's cell is %+v", state)
	}
	if state, err := cells["featured"](t.Context(), &story{Status: "draft"}); err != nil || state != nil {
		t.Errorf("a draft's cell is %+v", state)
	}
	if _, ok := bound.Editable["title"]; ok {
		t.Error("a text column writes its column")
	}
}

func TestRelationshipChoicesRequireTheRightKeyAndTitle(t *testing.T) {
	for name, build := range map[string]func(*story) *table.SelectColumn{
		"other key": func(s *story) *table.SelectColumn {
			return table.NewSelectColumn(&s.ID).Relationship(&s.Writer, &s.Writer.Name)
		},
		"other title": func(s *story) *table.SelectColumn {
			return table.NewSelectColumn(&s.WriterID).Relationship(&s.Writer, &s.Title)
		},
		"fixed choices": func(s *story) *table.SelectColumn {
			return table.NewSelectColumn(&s.WriterID).Relationship(&s.Writer, &s.Writer.Name).Options(form.Option("1", "Ada"))
		},
		"disabled choices": func(s *story) *table.SelectColumn {
			return table.NewSelectColumn(&s.WriterID).Relationship(&s.Writer, &s.Writer.Name).DisabledOptionsFunc(func(_ context.Context, _ string) bool { return true })
		},
	} {
		if _, err := bindTable(t, func(s *story) *table.Table { return table.New(build(s)) }); err == nil {
			t.Errorf("accepted %s", name)
		}
	}
}

func TestAnIPAddressCellIsTextThatOnlyItsFormChecks(t *testing.T) {
	type visit struct {
		ID      int64       `json:"id"`
		Address netip.Addr  `json:"address"`
		Proxy   *netip.Addr `json:"proxy"`
		Token   uuid.UUID   `json:"token"`
	}
	probe, v := bind.NewProbe[visit]()
	list, err := table.New(table.NewTextInputColumn(&v.Address), table.NewTextInputColumn(&v.Proxy), table.NewTextInputColumn(&v.Token)).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	for i, nullable := range []bool{false, true, false} {
		props := list.Schema.Columns[i].Props
		if _, typed := props["type"]; typed || (string(props["nullable"]) == "true") != nullable {
			t.Errorf("the %s input is %s", props["name"], props)
		}
	}
	for problem, column := range map[string]*table.TextInputColumn{
		"the address input column holds a netip.Addr, which Email doesn't apply to": table.NewTextInputColumn(&v.Address).Email(),
		"the address input column holds text, which Step doesn't apply to":          table.NewTextInputColumn(&v.Address).Step(1),
		"can't look in: leave Searchable off":                                       table.NewTextInputColumn(&v.Address).Searchable(),
	} {
		if _, err := table.New(column).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), problem) {
			t.Errorf("the table binds without %q: %v", problem, err)
		}
	}
}

func TestAPriceCellTakesADecimalAsTextWithADecimalKeyboard(t *testing.T) {
	type product struct {
		ID    int64           `json:"id"`
		Price numeric.Decimal `json:"price"`
	}
	probe, p := bind.NewProbe[product]()
	list, err := table.New(table.NewTextInputColumn(&p.Price).Step(0.01)).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	props := list.Schema.Columns[0].Props
	if _, typed := props["type"]; typed || string(props["inputMode"]) != `"decimal"` {
		t.Errorf("the price input's type is %s and its keyboard %s", props["type"], props["inputMode"])
	}
}
