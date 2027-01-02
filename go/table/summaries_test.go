package table_test

import (
	"encoding/json/v2"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type ledger struct {
	ID       int64    `json:"id"`
	Title    string   `json:"title"`
	Fee      *int64   `json:"fee"`
	Rating   float64  `json:"rating"`
	Approved bool     `json:"approved"`
	Tags     []string `json:"tags"`
}

func TestAColumnCarriesItsSummariesIntoTheSchema(t *testing.T) {
	probe, l := bindProbe[ledger]()
	bound, err := table.New(
		table.NewTextColumn(&l.Fee).Summarize(table.NewSum().Locale("vi-VN"), table.NewAverage()),
		table.NewTextColumn(&l.Title).Summarize(table.NewCount()),
	).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	encoded, err := json.Marshal(bound.Schema.Columns)
	if err != nil {
		t.Fatal(err)
	}
	// The corpus freezes the other summaries, but neither a count nor a locale.
	for _, want := range []string{`{"kind":"sum","locale":"vi-VN"}`, `"summarizers":[{"kind":"count"}]`} {
		if !strings.Contains(string(encoded), want) {
			t.Errorf("the columns %s hold no %s", encoded, want)
		}
	}
	if fee := bound.Summaries["fee"]; len(fee) != 2 || !fee[0].Integer {
		t.Errorf("the list sums the fees as %+v", fee)
	}
}

func TestInputsAndBarsSumUpTheirOwnColumn(t *testing.T) {
	probe, l := bindProbe[ledger]()
	bound, err := table.New(
		table.NewTextInputColumn(&l.Fee).Summarize(table.NewSum()),
		table.NewProgressColumn(&l.Rating).MaxValue(5).Summarize(table.NewAverage(), table.NewRange()),
	).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	if fee, rating := bound.Summaries["fee"], bound.Summaries["rating"]; len(fee) != 1 || !fee[0].Integer || len(rating) != 2 {
		t.Errorf("the list sums the fees as %+v and the ratings as %+v", fee, rating)
	}
	for want, build := range map[string]func(l *ledger) table.Column{
		"holds no number, which its sum summary needs": func(l *ledger) table.Column { return table.NewTextInputColumn(&l.Title).Summarize(table.NewSum()) },
		"which only an IconColumn draws": func(l *ledger) table.Column {
			return table.NewProgressColumn(&l.Rating).MaxValue(5).Summarize(table.NewCount().Icons())
		},
	} {
		probe, l := bindProbe[ledger]()
		if _, err := table.New(build(l)).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the table binds with %v, not a problem that says %q", err, want)
		}
	}
}

func TestADecimalSumsUpAndAveragesAndItsAverageIsADecimal(t *testing.T) {
	type invoice struct {
		ID    int64           `json:"id"`
		Total numeric.Decimal `json:"total"`
	}
	probe, i := bindProbe[invoice]()
	bound, err := table.New(table.NewTextColumn(&i.Total).Summarize(table.NewSum(), table.NewAverage(), table.NewRange())).
		Filters(table.NewQueryBuilder().Constraints(table.NewNumberConstraint(&i.Total))).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	if summaries := bound.Summaries["total"]; len(summaries) != 3 {
		t.Errorf("the total has the summaries %v", summaries)
	}
}

func TestASummaryTakesOnlyTheValuesItComputes(t *testing.T) {
	for want, build := range map[string]func(l *ledger) *table.TextColumn{
		"holds no number, which its sum summary needs": func(l *ledger) *table.TextColumn { return table.NewTextColumn(&l.Title).Summarize(table.NewSum()) },
		"holds no number, which its average summary needs": func(l *ledger) *table.TextColumn {
			return table.NewTextColumn(&l.Approved).Summarize(table.NewAverage())
		},
		"holds no number, text or moment, which its range summary needs": func(l *ledger) *table.TextColumn { return table.NewTextColumn(&l.Tags).Summarize(table.NewRange()) },
		"with two sum summaries: keep one": func(l *ledger) *table.TextColumn {
			return table.NewTextColumn(&l.Rating).Summarize(table.NewSum(), table.NewSum())
		},
		"the locale of the count summary": func(l *ledger) *table.TextColumn {
			return table.NewTextColumn(&l.Rating).Summarize(table.NewCount().Locale("en_US_US"))
		},
	} {
		probe, l := bindProbe[ledger]()
		if _, err := table.New(build(l)).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the table binds with %v, not a problem that says %q", err, want)
		}
	}
}

func TestACustomSummaryCarriesItsNameAndHowItsValueReads(t *testing.T) {
	probe, l := bindProbe[ledger]()
	bound, err := table.New(
		table.NewTextColumn(&l.Title).Summarize(
			table.NewCustomSummary[int64]("approvers", db.Raw("count(distinct approved)")),
			table.NewCustomSummary[string]("first_title", db.Raw("min(title)")).Label("First"),
		),
	).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	encoded, err := json.Marshal(bound.Schema.Columns)
	if err != nil {
		t.Fatal(err)
	}
	if want := `"summarizers":[{"kind":"custom","label":"Approvers","name":"approvers"},{"kind":"custom","label":"First","name":"first_title","plain":true}]`; !strings.Contains(string(encoded), want) {
		t.Errorf("the columns %s hold no %s", encoded, want)
	}
	if title := bound.Summaries["title"]; len(title) != 2 || title[0].Name != "approvers" || title[0].Aggregate.SQL != "count(distinct approved)" || !title[0].Integer {
		t.Errorf("the list sums the titles as %+v", title)
	}

	for want, build := range map[string]func(l *ledger) *table.TextColumn{
		"a summary's name is a lowercase identifier": func(l *ledger) *table.TextColumn {
			return table.NewTextColumn(&l.Title).Summarize(table.NewCustomSummary[int64]("Approvers", db.Raw("count(*)")))
		},
		"which is no number, text or moment": func(l *ledger) *table.TextColumn {
			return table.NewTextColumn(&l.Title).Summarize(table.NewCustomSummary[[]string]("tags", db.Raw("min(tags)")))
		},
		"with two approvers summaries: keep one": func(l *ledger) *table.TextColumn {
			return table.NewTextColumn(&l.Title).Summarize(table.NewCustomSummary[int64]("approvers", db.Raw("count(*)")), table.NewCustomSummary[int64]("approvers", db.Raw("count(*)")))
		},
		"can't sum up its approvers summary in the browser": func(l *ledger) *table.TextColumn {
			return table.NewTextColumn(&l.Title).Summarize(table.NewCustomSummary[int64]("approvers", db.Raw("count(*)")))
		},
	} {
		probe, l := bindProbe[ledger]()
		built := table.New(build(l))
		if strings.Contains(want, "browser") {
			built = built.ClientSide()
		}
		if _, err := built.BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the table binds with %v, not a problem that says %q", err, want)
		}
	}
}

func TestACountOfIconsCountsEachValueThatTheColumnDraws(t *testing.T) {
	probe, l := bindProbe[ledger]()
	bound, err := table.New(
		table.NewIconColumn(&l.Approved).Boolean().Summarize(table.NewCount().Icons()),
		table.NewIconColumn(&l.Title).Icons(table.ValueIcon("Draft", "pencil"), table.ValueIcon("Live", "eye")).Summarize(table.NewCount()),
	).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	encoded, err := json.Marshal(bound.Schema.Columns)
	if err != nil {
		t.Fatal(err)
	}
	if want := `"summarizers":[{"icons":true,"kind":"count"}]`; !strings.Contains(string(encoded), want) {
		t.Errorf("the columns %s hold no %s", encoded, want)
	}
	approved := bound.Summaries["approved"]
	if len(approved) != 1 || len(approved[0].Icons) != 2 || approved[0].Icons[0].Value != true || string(approved[0].Icons[1].JSON) != "false" {
		t.Errorf("the list counts the approvals as %+v", approved)
	}
	if title := bound.Summaries["title"]; len(title) != 1 || title[0].Icons != nil {
		t.Errorf("a count that counts no icon counts %+v", title)
	}
}

func TestACountOfIconsTakesTheIconsOfTheValues(t *testing.T) {
	for want, build := range map[string]func(l *ledger) table.Column{
		"counts its icons, which only an IconColumn draws": func(l *ledger) table.Column {
			return table.NewTextColumn(&l.Title).Summarize(table.NewCount().Icons())
		},
		"counts its icons, which IconFunc gives each record": func(l *ledger) table.Column {
			return table.NewIconColumn(&l.Approved).Boolean().Summarize(table.NewCount().Icons()).
				IconFunc(func(*ledger) schema.Icon { return schema.IconEye })
		},
		"holds a list, whose items a count can't tell apart": func(l *ledger) table.Column {
			return table.NewIconColumn(&l.Tags).Icons(table.ValueIcon("rust", "cog")).Summarize(table.NewCount().Icons())
		},
		"with two count summaries: keep one": func(l *ledger) table.Column {
			return table.NewIconColumn(&l.Approved).Boolean().Summarize(table.NewCount()).Summarize(table.NewCount().Icons())
		},
	} {
		probe, l := bindProbe[ledger]()
		if _, err := table.New(build(l)).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the table binds with %v, not a problem that says %q", err, want)
		}
	}
}

func TestAColumnOfSeveralCurrenciesGivesEachCellItsOwnAndTakesNoSum(t *testing.T) {
	type order struct {
		ID       int64           `json:"id"`
		Total    numeric.Decimal `json:"total"`
		Currency string          `json:"currency"`
	}
	currency := func(o *order) string { return o.Currency }
	probe, o := bindProbe[order]()
	bound, err := table.New(table.NewTextColumn(&o.Total).MoneyFunc(currency).Summarize(table.NewCount())).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	for code, want := range map[string]string{"jpy": "JPY", "USD": "USD", "": "", "euros": ""} {
		state, err := bound.Cells[0].State(t.Context(), &order{Currency: code})
		if err != nil {
			t.Fatal(err)
		}
		got := ""
		if state != nil {
			got = state.Currency
		}
		if got != want {
			t.Errorf("an amount in %q shows in %q, not %q", code, got, want)
		}
	}
	for _, summary := range []table.Summarizer{table.NewSum(), table.NewAverage(), table.NewRange()} {
		probe, o := bindProbe[order]()
		_, err := table.New(table.NewTextColumn(&o.Total).MoneyFunc(currency).Summarize(summary)).BindTable(probe, "")
		if err == nil || !strings.Contains(err.Error(), "amounts of several currencies have no") {
			t.Errorf("a summary of several currencies boots with %v", err)
		}
	}
}
