package table_test

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type writer struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type story struct {
	ID          int64      `json:"id"`
	Title       string     `json:"title"`
	Status      string     `json:"status"`
	Featured    bool       `json:"featured"`
	PublishedAt *time.Time `json:"published_at"`
	EmbargoOn   *date.Date `json:"embargo_on"`
	Fee         *float64   `json:"fee"`
	Words       int        `json:"words"`
	Palette     []string   `json:"palette"`
	WriterID    *int64     `json:"writer_id"`
	Writer      *writer    `json:"writer,omitzero" model:"belongs_to"`
}

func bindTable(t *testing.T, build func(s *story) *table.Table) (bind.Table, error) {
	t.Helper()
	probe, s := bind.NewProbe[story]()

	return build(s).BindTable(probe, "title")
}

func TestATableRefusesTheFilesThatItCantOpen(t *testing.T) {
	for problem, build := range map[string]func(s *story) *table.Table{
		"the palette column opens its images' files, which it reads from no disk: call Disk": func(s *story) *table.Table {
			return table.New(table.NewImageColumn(&s.Palette).Decorative().Openable())
		},
		"the table's expansion opens the files of its palette entry: open them on the View page": func(s *story) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).Expand(entries.New(entries.NewFileEntry(&s.Palette).Disk("public")))
		},
	} {
		if _, err := bindTable(t, build); err == nil || !strings.Contains(err.Error(), problem) {
			t.Errorf("the table binds with %v, which doesn't say %q", err, problem)
		}
	}
}

func TestACustomColumnSearchesAndDescribesAsATextColumnDoes(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewCustomColumn(&s.Title, "Headline").
				SearchableIndividually().
				WithoutSearchFolding().
				Tooltip("The front page's headline").
				Description(&s.Status).
				DescriptionFunc(func(_ context.Context, s *story) string { return strings.ToUpper(s.Status) }),
			table.NewCustomColumn(&s.Status, "Stage").SearchableIndividually().WithoutGlobalSearch(),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	headline := bound.Schema.Columns[0].Props
	for prop, want := range map[string]string{
		"searchable": "true", "searchableIndividually": "true", "tooltip": `"The front page's headline"`, "description": `"status"`,
	} {
		if string(headline[prop]) != want {
			t.Errorf("the headline's %s is %s, not %s", prop, headline[prop], want)
		}
	}
	if got := bound.Searchable; !slices.Equal(got, []string{"title"}) {
		t.Errorf("the table's search looks in %v", got)
	}
	if !slices.Equal(bound.Exact, []string{"title"}) || len(bound.Individual) != 2 {
		t.Errorf("the exact columns are %v, and those with a search of their own %v", bound.Exact, bound.Individual)
	}
	if len(bound.Cells) != 1 {
		t.Fatalf("%d columns give their cells a state", len(bound.Cells))
	}
	state, err := bound.Cells[0].State(t.Context(), &story{Status: "draft"})
	if err != nil || state == nil || state.Description == nil || *state.Description != "DRAFT" || state.Tooltip != nil {
		t.Errorf("a draft's cell is %+v", state)
	}

	_, err = bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewCustomColumn(&s.Words, "Length").WithoutSearchFolding(),
			table.NewCustomColumn(&s.Status, "Stage").TooltipFunc(func(context.Context, *writer) string { return "" }),
		)
	})
	for _, want := range []string{"the words column holds int, but WithoutSearchFolding matches text alone", "the status column's functions take a *writer, but the table lists "} {
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the table binds without %q: %v", want, err)
		}
	}
}

func TestAColumnRefusesAFormatThatItsColumnCantShow(t *testing.T) {
	tests := map[string]struct {
		build func(s *story) *table.Table
		want  string
	}{
		"no visible lines": {
			func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title).LineClamp(0)) },
			"LineClamp needs 1 to 255 lines",
		},
		"a date of text": {
			func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title).Date()) },
			"whose type is string, shows a date",
		},
		"yes or no of text": {
			func(s *story) *table.Table { return table.New(table.NewIconColumn(&s.Status).Boolean()) },
			"whose type is string, shows yes or no",
		},
		"an icon column without icons": {
			func(s *story) *table.Table { return table.New(table.NewIconColumn(&s.ID)) },
			"shows no icon",
		},
		"an icon of a value that isn't one": {
			func(s *story) *table.Table {
				return table.New(table.NewTextColumn(&s.Status).Icons(table.ValueIcon(func() {}, schema.IconPencil)))
			},
			"the status column maps a value that isn't text, a number or a boolean",
		},
		"a ternary filter of a required text": {
			func(s *story) *table.Table {
				return table.New(table.NewTextColumn(&s.Title)).Filters(table.NewTernaryFilter(&s.Title))
			},
			"neither a bool nor nullable",
		},
		"a time zone of a date": {
			func(s *story) *table.Table {
				return table.New(table.NewTextColumn(&s.EmbargoOn).Date().Timezone("Asia/Ho_Chi_Minh"))
			},
			"holds a date, which no time zone shifts",
		},
		"a time zone of text": {
			func(s *story) *table.Table {
				return table.New(table.NewTextColumn(&s.Title).Timezone("Asia/Ho_Chi_Minh"))
			},
			"which only a time.Time column holds",
		},
		"a time zone that isn't one": {
			func(s *story) *table.Table {
				return table.New(table.NewTextColumn(&s.PublishedAt).Timezone("Mars/Olympus"))
			},
			`the published_at column's time zone: "Mars/Olympus" isn't a time zone of the IANA database`,
		},
		"a poll of a millisecond": {
			func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title)).Poll(time.Millisecond) },
			"more often than once a second",
		},
		"bullets of text": {
			func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title).Bulleted()) },
			"holds no list",
		},
		"Markdown of a number": {
			func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Words).Markdown()) },
			"holds no text",
		},
		"a date style of text": {
			func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title).DateTimeTooltip()) },
			"are a date's",
		},
		"wrapped icons of one value": {
			func(s *story) *table.Table {
				return table.New(table.NewIconColumn(&s.Featured).Boolean().Wrap())
			},
			"holds one value, whose icon Wrap can't wrap",
		},
		"a cell's function over another model": {
			func(s *story) *table.Table {
				return table.New(table.NewTextColumn(&s.Title).TooltipFunc(func(context.Context, *writer) string { return "" }))
			},
			"the title column's functions take a *writer, but the table lists story",
		},
		"a search of a list of colors": {
			func(s *story) *table.Table { return table.New(table.NewColorColumn(&s.Palette).Searchable()) },
			"the palette column holds a list, which the search, matching text with LIKE, can't look in",
		},
		"a sort by a list of icons": {
			func(s *story) *table.Table {
				return table.New(table.NewIconColumn(&s.Palette).Icons(table.ValueIcon("#000000", "circle")).Sortable())
			},
			"the palette column holds a list, which the table can't sort by",
		},
		"bullets of one related record": {
			func(s *story) *table.Table {
				return table.New(table.NewTextColumn(&s.Writer.Name).Bulleted())
			},
			"the writer__name column, whose type is string, holds no list",
		},
		"a date of a computed number": {
			func(s *story) *table.Table {
				return table.New(table.NewComputedTextColumn("pages", func(_ context.Context, s *story) int { return s.Words / 300 }).Date())
			},
			"the pages column, whose type is int, shows a date",
		},
		"a link to the related record of a field": {
			func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title).URLToRelated()) },
			"the title column shows no related record that URLToRelated can link to",
		},
		"a peek from a field": {
			func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title).Peek()) },
			"the title column shows no related record that Peek can open",
		},
		"a peek at no entry": {
			func(s *story) *table.Table {
				return table.New(table.NewTextColumn(&s.Writer.Name).PeekFunc(func(*writer) *entries.Peek { return entries.NewPeek() }))
			},
			"the writer__name column's PeekFunc: it chooses no entry",
		},
		"a peek at the entries of another model": {
			func(s *story) *table.Table {
				return table.New(table.NewTextColumn(&s.Writer.Name).PeekFunc(func(s *story) *entries.Peek { return entries.NewPeek(&s.Title) }))
			},
			"the writer__name column's PeekFunc chooses entries of a *story, but its relationship relates a *writer",
		},
		"Markdown of an untyped value": {
			func(s *story) *table.Table {
				return table.New(table.NewComputedTextColumn("summary", func(_ context.Context, s *story) any { return s.Title }).Markdown())
			},
			"the summary column, whose type is interface {}, holds no text",
		},
		"a locale that isn't one": {
			func(s *story) *table.Table {
				return table.New(table.NewTextColumn(&s.Fee).Compact().Locale("en_US_US"))
			},
			`"en_US_US" isn't a BCP 47 language tag`,
		},
	}
	for name, test := range tests {
		t.Run(name, func(t *testing.T) {
			_, err := bindTable(t, test.build)
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the error is %v, not one that says %q", err, test.want)
			}
		})
	}
}

func TestAClampedColumnWrapsItsText(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title).LineClamp(2), table.NewTextColumn(&s.Status))
	})
	if err != nil {
		t.Fatal(err)
	}
	for i, want := range []map[string]any{{"lineClamp": 2.0, "wrap": true}, {"lineClamp": nil, "wrap": nil}} {
		encoded, err := json.Marshal(bound.Schema.Columns[i])
		if err != nil {
			t.Fatal(err)
		}
		var column map[string]any
		if err := json.Unmarshal(encoded, &column); err != nil {
			t.Fatal(err)
		}
		for prop, value := range want {
			if column[prop] != value {
				t.Errorf("the column %d's %s is %v, want %v", i, prop, column[prop], value)
			}
		}
	}
}

func TestFiltersKeepTheRecordsOfTheirValue(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Filters(
			table.NewTernaryFilter(&s.Featured).Default(true),
			table.NewTernaryFilter(&s.PublishedAt),
			table.NewSelectFilter(&s.Words).Options(form.Option("100", "Short"), form.Option("1000", "Long")).Multiple(),
			table.NewSelectFilter(&s.Status).Options(form.Option("draft", "Draft")).EmptyOption(),
			table.NewRelationshipSelectFilter(&s.Writer, &s.Writer.Name),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	featured, published, words, status, author := bound.Filters[0], bound.Filters[1], bound.Filters[2], bound.Filters[3], bound.Filters[4]
	tests := []struct {
		filter bind.Filter
		value  schema.FilterValue
		want   []bind.Constraint
	}{
		{featured, schema.FilterValue{Value: "0"}, []bind.Constraint{{Column: "featured", Op: bind.ConstraintEq, Values: []any{false}}}},
		{featured, schema.FilterValue{Value: "maybe"}, nil},
		{published, schema.FilterValue{Value: "1"}, []bind.Constraint{{Column: "published_at", Op: bind.ConstraintNotNull}}},
		{words, schema.FilterValue{Values: []string{"100", "5", "x"}}, []bind.Constraint{{Column: "words", Op: bind.ConstraintIn, Values: []any{int64(100)}}}},
		{status, schema.FilterValue{Value: "__empty"}, []bind.Constraint{{Column: "status", Op: bind.ConstraintNull}}},
		{author, schema.FilterValue{Value: "4"}, []bind.Constraint{{Column: "writer_id", Op: bind.ConstraintEq, Values: []any{"4"}}}},
	}
	for _, test := range tests {
		if got, err := test.filter.Constrain(context.Background(), test.value); err != nil || !reflect.DeepEqual(got, test.want) {
			t.Errorf("the %s filter keeps %+v for %+v, not %+v", test.filter.Name, got, test.value, test.want)
		}
	}
	if featured.Default == nil || featured.Default.Value != "1" {
		t.Errorf("the featured filter's default is %+v", featured.Default)
	}
	if author.Name != "writer" || author.Options == nil {
		t.Errorf("the relationship's filter is %+v", author)
	}
}

// Laravel Go loads the count of its stories into it.
type desk struct {
	ID           int64   `json:"id"`
	Name         string  `json:"name"`
	Stories      []story `json:"stories,omitzero" model:"has_many"`
	StoriesCount *int64  `json:"stories_count,omitzero" model:"count"`
}

type bareDesk struct {
	ID      int64   `json:"id"`
	Stories []story `json:"stories,omitzero" model:"has_many"`
}

func TestACountColumnShowsItsRelationshipsCount(t *testing.T) {
	probe, d := bind.NewProbe[desk]()
	bound, err := table.New(
		table.NewTextColumn(&d.Name),
		table.NewCountTextColumn(&d.Stories).Sortable(),
	).BindTable(probe, "name")
	if err != nil {
		t.Fatal(err)
	}

	if !reflect.DeepEqual(bound.Counts, map[string]string{"stories_count": "stories"}) || !reflect.DeepEqual(bound.Sortable, []string{"stories_count"}) {
		t.Errorf("the table counts %v and sorts %v", bound.Counts, bound.Sortable)
	}
	got, err := json.Marshal(bound.Schema.Columns[1])
	if err != nil {
		t.Fatal(err)
	}
	want := `{"component":"TextColumn","name":"stories_count","label":"Stories count","sortable":true,"searchable":false,"toggleable":false,"alignment":"end","card":"meta"}`
	if !equalJSON(t, got, want) {
		t.Errorf("the count column is\n%s\nnot\n%s", got, want)
	}
}

func TestARelatedOrComputedColumnFormatsWhatItsTypeHolds(t *testing.T) {
	probe, d := bind.NewProbe[desk]()
	bound, err := table.New(
		table.NewRelationshipTextColumn(&d.Stories, func(s *story) *string { return &s.Title }).Bulleted().LimitList(2).ExpandableLimitedList(),
		table.NewComputedTextColumn("opened", func(context.Context, *desk) time.Time { return time.Time{} }).Date().Timezone("Asia/Ho_Chi_Minh"),
	).BindTable(probe, "name")
	if err != nil {
		t.Fatal(err)
	}
	if _, ok := bound.Related["stories__title"]; !ok {
		t.Errorf("the table loads %v, not the stories' titles", bound.Related)
	}
	encoded, err := json.Marshal(bound.Schema.Columns[0])
	if err != nil {
		t.Fatal(err)
	}
	var column map[string]any
	if err := json.Unmarshal(encoded, &column); err != nil {
		t.Fatal(err)
	}
	for prop, want := range map[string]any{"name": "stories__title", "bulleted": true, "limitList": 2.0, "expandableLimitedList": true} {
		if column[prop] != want {
			t.Errorf("the stories' column's %s is %v, want %v", prop, column[prop], want)
		}
	}
}

func TestALoadedColumnReadsAPagesValuesInOneCall(t *testing.T) {
	var asked [][]string
	views := func(_ context.Context, names []string) (map[string]int, error) {
		asked = append(asked, names)
		return map[string]int{"News": 120}, nil
	}
	probe, d := bind.NewProbe[desk]()
	bound, err := table.New(
		table.NewTextColumn(&d.Name),
		table.NewComputedTextColumn("initial", func(_ context.Context, d *desk) string { return d.Name[:1] }).Lazy(),
		table.NewLoadedTextColumn("views", func(d *desk) string { return d.Name }, views).Numeric(0),
	).BindTable(probe, "name")
	if err != nil {
		t.Fatal(err)
	}
	if lazy := bound.LazyColumns(); !slices.Equal(lazy, []string{"initial", "views"}) {
		t.Errorf("the lazy columns are %v", lazy)
	}
	states, err := bound.LazyStates(t.Context(), []any{&desk{Name: "News"}, &desk{Name: "Events"}})
	if err != nil {
		t.Fatal(err)
	}
	for at, want := range []map[string]string{{"initial": `"N"`, "views": "120"}, {"initial": `"E"`, "views": "null"}} {
		for name, value := range want {
			if got := string(states[at][name]); got != value {
				t.Errorf("record %d's %s is %s, want %s", at, name, got, value)
			}
		}
	}
	if len(asked) != 1 || !slices.Equal(asked[0], []string{"News", "Events"}) {
		t.Errorf("the values were read for %v, want one call for the page", asked)
	}

	failing := func(context.Context, []string) (map[string]int, error) { return nil, errors.New("analytics is down") }
	bound, err = table.New(table.NewLoadedTextColumn("views", func(d *desk) string { return d.Name }, failing)).BindTable(probe, "name")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := bound.LazyStates(t.Context(), []any{&desk{Name: "News"}}); err == nil || err.Error() != "analytics is down" {
		t.Errorf("a service that fails gives %v", err)
	}

	_, err = table.New(table.NewLoadedTextColumn("views", func(d *desk) string { return d.Name }, views).SortableBy(&d.Name)).BindTable(probe, "name")
	if want := "the views column loads its values after the rows, so the list can't sort by it or search it"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a loaded column that sorts says %v", err)
	}
}

// The photos of each desk, which a table of their own would hold.
type deskPhotos struct {
	asked *[][]string
}

func (p deskPhotos) Load(_ context.Context, desks []*desk) ([][]string, error) {
	var names []string
	photos := make([][]string, len(desks))
	for at, d := range desks {
		names = append(names, d.Name)
		if d.Name == "News" {
			photos[at] = []string{"front.jpg"}
		}
	}
	*p.asked = append(*p.asked, names)

	return photos, nil
}

func TestAComputedCustomColumnShowsWhatItsFunctionReturns(t *testing.T) {
	length := func(_ context.Context, d *desk) int { return len(d.Name) }
	probe, d := bind.NewProbe[desk]()
	bound, err := table.New(
		table.NewComputedCustomColumn("length", "Bar", length).SortableBy(&d.Name).SearchableBy(&d.Name),
	).BindTable(probe, "name")
	if err != nil {
		t.Fatal(err)
	}
	encoded, err := json.Marshal(bound.Schema.Columns[0])
	if err != nil {
		t.Fatal(err)
	}
	var column map[string]any
	if err := json.Unmarshal(encoded, &column); err != nil {
		t.Fatal(err)
	}
	if column["name"] != "length" || column["component"] != "Bar" || column["sortable"] != true || column["searchable"] != true || column["lazy"] != nil {
		t.Errorf("the column is %s", encoded)
	}
	if len(bound.Computed) != 1 || bound.Computed[0].State(t.Context(), &desk{Name: "News"}) != 4 {
		t.Errorf("the table computes %+v", bound.Computed)
	}

	probe, _ = bind.NewProbe[desk]()
	_, err = table.New(table.NewComputedCustomColumn("length", "Bar", length).Sortable()).BindTable(probe, "name")
	if err == nil || !strings.Contains(err.Error(), "SortableBy") {
		t.Errorf("a computed column sorts by itself: %v", err)
	}
}

func TestARelatedCustomColumnLoadsAPagesValuesAfterTheRowsInOneCall(t *testing.T) {
	var asked [][]string
	probe, d := bind.NewProbe[desk]()
	bound, err := table.New(
		table.NewTextColumn(&d.Name),
		table.NewRelatedCustomColumn[desk, []string]("photos", "PhotoStrip", deskPhotos{&asked}).
			Props(map[string]int{"size": 48}).
			Label("Photos"),
	).BindTable(probe, "name")
	if err != nil {
		t.Fatal(err)
	}
	photos := bound.Schema.Columns[1]
	if photos.Component != "PhotoStrip" {
		t.Errorf("the column's component is %s", photos.Component)
	}
	for prop, want := range map[string]string{"name": `"photos"`, "custom": `"column"`, "lazy": "true", "props": `{"size":48}`} {
		if got := string(photos.Props[prop]); got != want {
			t.Errorf("the column's %s is %s, want %s", prop, got, want)
		}
	}
	if lazy := bound.LazyColumns(); !slices.Equal(lazy, []string{"photos"}) {
		t.Errorf("the lazy columns are %v", lazy)
	}
	states, err := bound.LazyStates(t.Context(), []any{&desk{Name: "News"}, &desk{Name: "Events"}})
	if err != nil {
		t.Fatal(err)
	}
	// A list with no rows is empty, as Rust's Vec of the same value serializes.
	for at, want := range []string{`["front.jpg"]`, "[]"} {
		if got := string(states[at]["photos"]); got != want {
			t.Errorf("record %d's photos are %s, want %s", at, got, want)
		}
	}
	if len(asked) != 1 || !slices.Equal(asked[0], []string{"News", "Events"}) {
		t.Errorf("the values were read for %v, want one call for the page", asked)
	}

	bound, err = table.New(table.NewCustomColumn(&d.Name, "DeskName")).BindTable(probe, "name")
	if err != nil {
		t.Fatal(err)
	}
	if _, ok := bound.Schema.Columns[0].Props["lazy"]; ok || len(bound.LazyColumns()) > 0 {
		t.Errorf("a column of the model's own is lazy: %s", bound.Schema.Columns[0].Props["lazy"])
	}

	_, err = table.New(table.NewRelatedCustomColumn[desk, []string]("photos", "PhotoStrip", deskPhotos{&asked}).Sortable()).BindTable(probe, "name")
	if want := "the photos column loads its values after the rows, so the list can't sort by it or search it"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a related column that sorts says %v", err)
	}
}

type deskPhoto struct{ file string }

func (p deskPhoto) NamedImage(context.Context) schema.NamedImage {
	return schema.NamedImage{Name: p.file}
}

type deskGallery struct{}

func (deskGallery) Load(context.Context, []*desk) ([][]deskPhoto, error) {
	return [][]deskPhoto{{{"front.jpg"}}, nil}, nil
}

func TestARelatedImageColumnLoadsNamedImagesAfterTheRows(t *testing.T) {
	probe, _ := bind.NewProbe[desk]()
	bound, err := table.New(table.NewRelatedImageColumn("photos", deskGallery{}).Limit(3)).BindTable(probe, "name")
	if err != nil {
		t.Fatal(err)
	}
	if lazy := string(bound.Schema.Columns[0].Props["lazy"]); lazy != "true" {
		t.Errorf("the column's lazy is %q", lazy)
	}
	states, err := bound.LazyStates(t.Context(), []any{&desk{Name: "News"}, &desk{Name: "Events"}})
	if err != nil {
		t.Fatal(err)
	}
	for at, want := range []string{`[{"name":"front.jpg"}]`, "[]"} {
		if got := string(states[at]["photos"]); got != want {
			t.Errorf("record %d's photos are %s, want %s", at, got, want)
		}
	}

	_, err = table.New(table.NewRelatedImageColumn("photos", deskGallery{}).Disk("local")).BindTable(probe, "name")
	if want := "the photos column's images come with their own URLs"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a related column that reads a disk says %v", err)
	}
}

func TestACountColumnRefusesWhatItCantShow(t *testing.T) {
	bareProbe, bare := bind.NewProbe[bareDesk]()
	if _, err := table.New(table.NewCountTextColumn(&bare.Stories)).BindTable(bareProbe, ""); err == nil ||
		!strings.Contains(err.Error(), "StoriesCount *int64 `json:\"stories_count,omitzero\" model:\"count\"`") {
		t.Errorf("a model with no count field fails with %v", err)
	}

	probe, d := bind.NewProbe[desk]()
	for name, build := range map[string]*table.Table{
		"a column": table.New(table.NewCountTextColumn(&d.Name)),
		"a search": table.New(table.NewCountTextColumn(&d.Stories).Searchable()),
		"a cursor": table.New(table.NewCountTextColumn(&d.Stories).Sortable()).CursorPaginate(),
	} {
		if _, err := build.BindTable(probe, ""); err == nil {
			t.Errorf("a count with %s binds", name)
		}
	}
	if _, err := table.New(table.NewCountTextColumn(&d.Stories)).CursorPaginate().BindTable(probe, ""); err != nil {
		t.Errorf("an unsortable count under a cursor fails with %v", err)
	}
}

func TestAHiddenColumnLeavesTheTableWithItsFilters(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.Title).Searchable(),
			table.NewTextColumn(&s.Status).Hidden(),
		).Filters(
			table.NewSelectFilter(&s.Status).Options(form.Option("draft", "Draft")),
			table.NewTernaryFilter(&s.Featured).Name("pinned").AlwaysVisible(),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	if len(bound.Schema.Columns) != 1 {
		t.Errorf("the table shows %d columns, not the title alone", len(bound.Schema.Columns))
	}
	if len(bound.Filters) != 1 || bound.Filters[0].Name != "pinned" {
		t.Fatalf("the table's filters are %v, not the featured filter alone, named pinned", bound.Filters)
	}
	filter, err := json.Marshal(bound.Schema.Filters[0])
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"component":"TernaryFilter","label":"Featured","name":"pinned","alwaysOn":true}`; string(filter) != want {
		t.Errorf("the filter's schema is %s, not %s", filter, want)
	}
}

func TestAColumnShownToSomeUsersLeavesTheListOfTheOthers(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.Title).Searchable(),
			table.NewTextColumn(&s.Fee).Sortable().Searchable().VisibleFor(func() auth.Ability[member] {
				return func(_ context.Context, user *member) error { return auth.Allow(user.Admin) }
			}),
		).Filters(table.NewTernaryFilter(&s.Fee))
	})
	if err != nil {
		t.Fatal(err)
	}
	list, withheld, err := bound.For(auth.WithUser(context.Background(), &member{ID: 2}))
	if err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(withheld, []string{"fee"}) || slices.Contains(list.Sortable, "fee") || slices.Contains(list.Searchable, "fee") || len(list.Filters) != 0 {
		t.Errorf("the editor's list withholds %v, sorts by %v, searches %v and filters by %v", withheld, list.Sortable, list.Searchable, list.Filters)
	}
	if declared := list.Withheld(withheld).Table(bound.Schema); len(declared.Columns) != 1 || len(declared.Filters) != 0 {
		t.Errorf("the editor's table has %d columns and %d filters, not the title alone", len(declared.Columns), len(declared.Filters))
	}
	if list, withheld, err := bound.For(auth.WithUser(context.Background(), &member{ID: 1, Admin: true})); err != nil || withheld != nil || list != &bound {
		t.Errorf("an admin's list withholds %v (%v)", withheld, err)
	}
}

// The fee's ability shows it to an admin.
type member struct {
	ID    int64
	Admin bool
}

func (m member) AuthIdentifier() string    { return fmt.Sprint(m.ID) }
func (m member) AuthPassword() string      { return "" }
func (m member) AuthRememberToken() string { return "" }

func TestQueryBuilderAndGroupsRespectColumnVisibility(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.Title),
			table.NewTextColumn(&s.Status).Hidden(),
			table.NewTextColumn(&s.Words).VisibleFor(func() auth.Ability[member] {
				return func(_ context.Context, user *member) error { return auth.Allow(user.Admin) }
			}),
		).DefaultGroup(table.NewGroup(&s.Words)).Filters(table.NewQueryBuilder().Constraints(
			table.NewTextConstraint(&s.Title), table.NewTextConstraint(&s.Status), table.NewNumberConstraint(&s.Words),
		))
	})
	if err != nil {
		t.Fatal(err)
	}
	raw := "group=words&filter[builder][0][constraint]=words&filter[builder][0][operator]=equals&filter[builder][0][value]=100"
	for _, admin := range []bool{false, true} {
		ctx := auth.WithUser(t.Context(), &member{ID: 1, Admin: admin})
		list, hidden, err := bound.For(ctx)
		if err != nil {
			t.Fatal(err)
		}
		declared := list.Withheld(hidden).Table(bound.Schema)
		shown := string(declared.Filters[0].Props["constraints"])
		if strings.Contains(shown, "status") || strings.Contains(shown, "words") != admin || !strings.Contains(shown, "title") {
			t.Errorf("admin=%v sees constraints %s", admin, shown)
		}
		q := bind.ParseQuery(raw, list)
		if (q.Group != nil) != admin || (declared.DefaultGroup != nil) != admin {
			t.Errorf("admin=%v groups by %v", admin, q.Group)
		}
		constraints, err := list.Filters[0].Constrain(ctx, q.Filters["builder"])
		if err != nil || (len(constraints) > 0) != admin {
			t.Errorf("admin=%v filters by %v (%v)", admin, constraints, err)
		}
	}
}

func TestAFilterAndATabShowOnlyToTheUsersWhomTheyAreFor(t *testing.T) {
	admins := func() auth.Ability[member] {
		return func(_ context.Context, user *member) error { return auth.Allow(user.Admin) }
	}
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).
			Filters(table.NewTernaryFilter(&s.Featured).VisibleFor(admins), table.NewTernaryFilter(&s.PublishedAt)).
			FiltersFormSchema(
				table.NewFiltersSection("Home page").Filters("featured"),
				table.NewFiltersGrid(2).Filters("published_at"),
			).
			Tabs(table.NewTab("drafts").Filter(&s.Status, "draft").VisibleFor(admins), table.NewTab("all")).
			DefaultTab("drafts")
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, admin := range []bool{false, true} {
		list, hidden, err := bound.For(auth.WithUser(t.Context(), &member{ID: 1, Admin: admin}))
		if err != nil {
			t.Fatal(err)
		}
		declared := list.Withheld(hidden).Table(bound.Schema)
		filters, tabs := len(declared.Filters), len(declared.Tabs)
		if (filters == 2) != admin || (tabs == 2) != admin || filters == 0 || tabs == 0 || (declared.DefaultTab != nil) != admin {
			t.Errorf("admin=%v sees the filters %+v and the tabs %+v, opened on %v", admin, declared.Filters, declared.Tabs, declared.DefaultTab)
		}
		if laid := declared.FiltersFormSchema; (len(laid) == 2) != admin || !slices.Equal(laid[len(laid)-1].Filters, []string{"published_at"}) {
			t.Errorf("admin=%v reads the filters laid out in %+v", admin, laid)
		}
		q := bind.ParseQuery("tab=drafts&filter[featured]=1&filter[published_at]=1", list)
		if (len(q.Filters) == 2) != admin || len(q.Filters) == 0 {
			t.Errorf("admin=%v filters by %v", admin, q.Filters)
		}
		unread, err := list.Unread(auth.WithUser(t.Context(), &member{ID: 1, Admin: admin}), "tab=drafts&filter[featured]=1")
		if err != nil || (len(unread) == 0) != admin {
			t.Errorf("admin=%v: the list doesn't read %v (%v)", admin, unread, err)
		}
	}
}

func TestRelationshipGroupRespectsForeignKeyVisibility(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.Title),
			table.NewTextColumn(&s.WriterID).VisibleFor(func() auth.Ability[member] {
				return func(_ context.Context, user *member) error { return auth.Allow(user.Admin) }
			}),
		).DefaultGroup(table.NewGroup(&s.Writer.Name))
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, admin := range []bool{false, true} {
		list, hidden, err := bound.For(auth.WithUser(t.Context(), &member{ID: 1, Admin: admin}))
		if err != nil {
			t.Fatal(err)
		}
		declared := list.Withheld(hidden).Table(bound.Schema)
		if (len(declared.Groups) != 0) != admin || (declared.DefaultGroup != nil) != admin || (len(list.Groups) != 0) != admin {
			t.Errorf("admin=%v sees groups %v with default %v and bindings %v", admin, declared.Groups, declared.DefaultGroup, list.Groups)
		}
	}
}

func TestARelationFollowsItsForeignKeyAndItsTitle(t *testing.T) {
	for name, test := range map[string]struct {
		column func(s *story) *table.TextColumn
		// What the builder offers the user who sees no column of the relationship.
		constraints []string
	}{
		"a withheld foreign key": {func(s *story) *table.TextColumn { return table.NewTextColumn(&s.WriterID) }, []string{"title"}},
		"a withheld title":       {func(s *story) *table.TextColumn { return table.NewTextColumn(&s.Writer.Name) }, []string{"title", "writer"}},
	} {
		t.Run(name, func(t *testing.T) {
			build := func(column func(s *story) *table.TextColumn) bind.Table {
				bound, err := bindTable(t, func(s *story) *table.Table {
					return table.New(table.NewTextColumn(&s.Title), column(s)).Filters(
						table.NewRelationshipSelectFilter(&s.Writer, &s.Writer.Name),
						table.NewQueryBuilder().Constraints(table.NewTextConstraint(&s.Title), table.NewRelationshipConstraint(&s.Writer)),
					)
				})
				if err != nil {
					t.Fatal(err)
				}
				return bound
			}
			check := func(list bind.Table, declared schema.Table, filters, constraints []string) {
				t.Helper()
				var bound, shown, offered []string
				for _, filter := range list.Filters {
					bound = append(bound, filter.Name)
				}
				for _, filter := range declared.Filters {
					shown = append(shown, filter.Name)
				}
				if !slices.Equal(bound, filters) || !slices.Equal(shown, filters) {
					t.Errorf("the list filters by %v and shows %v, want %v", bound, shown, filters)
				}
				var rules []schema.QueryConstraint
				if err := json.Unmarshal(declared.Filters[len(declared.Filters)-1].Props["constraints"], &rules); err != nil {
					t.Fatal(err)
				}
				for _, rule := range rules {
					offered = append(offered, rule.Name)
				}
				if !slices.Equal(offered, constraints) {
					t.Errorf("the builder offers %v, want %v", offered, constraints)
				}
			}

			hidden := build(func(s *story) *table.TextColumn { return test.column(s).Hidden() })
			check(hidden, hidden.Schema, []string{"builder"}, test.constraints)
			checked := build(func(s *story) *table.TextColumn { return test.column(s).VisibleFor(admins) })
			for _, admin := range []bool{false, true} {
				list, withheld, err := checked.For(auth.WithUser(t.Context(), &member{ID: 1, Admin: admin}))
				if err != nil {
					t.Fatal(err)
				}
				filters, constraints := []string{"builder"}, test.constraints
				if admin {
					filters, constraints = []string{"writer", "builder"}, []string{"title", "writer"}
				}
				check(*list, list.Withheld(withheld).Table(checked.Schema), filters, constraints)
			}
		})
	}
}

func TestWhatShowsARelationshipLeavesAClientsTableWithItsKeptOutForeignKey(t *testing.T) {
	probe, s := bind.NewProbe[story]()
	bound, err := table.New(
		table.NewTextColumn(&s.Title).Sortable().Searchable(),
		table.NewTextColumn(&s.Writer.Name).Sortable().Searchable(),
		table.NewComputedTextColumn("byline", func(_ context.Context, s *story) string { return fmt.Sprint(s.WriterID) }).SortableBy(&s.Title),
	).
		Searchable(&s.Writer.Name).
		Filters(
			table.NewRelationshipSelectFilter(&s.Writer, &s.Writer.Name),
			table.NewQueryBuilder().Constraints(table.NewTextConstraint(&s.Title), table.NewRelationshipConstraint(&s.Writer)),
		).
		DefaultGroup(table.NewGroup(&s.Writer.Name)).
		BindTable(probe, "title")
	if err != nil {
		t.Fatal(err)
	}
	for name, test := range map[string]struct {
		keptOut []any
		want    []string
	}{
		"its foreign key": {[]any{&s.WriterID}, []string{"title"}},
		"itself":          {[]any{&s.Writer}, []string{"title"}},
		// A function may read the kept-out column, so what it computes leaves with any.
		"another column": {[]any{&s.Fee}, []string{"title", "writer__name"}},
	} {
		t.Run(name, func(t *testing.T) {
			kept, err := probe.KeptOut(test.keptOut)
			if err != nil {
				t.Fatal(err)
			}
			list, withheld, err := bound.ForClient(t.Context(), kept)
			if err != nil {
				t.Fatal(err)
			}
			declared := list.Withheld(withheld).Table(bound.Schema)
			var columns []string
			for _, column := range declared.Columns {
				var name string
				if err := json.Unmarshal(column.Props["name"], &name); err != nil {
					t.Fatal(err)
				}
				columns = append(columns, name)
			}
			if !slices.Equal(columns, test.want) || !slices.Equal(list.Sortable, test.want) || len(list.Computed) != 0 {
				t.Errorf("a client reads %v, sorts by %v and reads %d computed columns, want %v", columns, list.Sortable, len(list.Computed), test.want)
			}
			shows := slices.Contains(test.want, "writer__name")
			if (len(list.SearchRelated) > 0) != shows || (len(list.Related) > 0) != shows {
				t.Errorf("a client searches %v and reads %v", list.SearchRelated, list.Related)
			}
			if (len(list.Groups) > 0) != shows || (declared.DefaultGroup != nil) != shows {
				t.Errorf("a client groups by %v, at first by %v", list.Groups, declared.DefaultGroup)
			}
			if filters := len(list.Filters); (filters == 2) != shows {
				t.Errorf("a client filters by %d filters", filters)
			}
			if constraints := string(declared.Filters[len(declared.Filters)-1].Props["constraints"]); strings.Contains(constraints, `"writer"`) != shows {
				t.Errorf("a client's query builder offers %s", constraints)
			}
		})
	}
}

func admins() auth.Ability[member] {
	return func(_ context.Context, user *member) error { return auth.Allow(user.Admin) }
}

func TestTheSearchNamesWhatItLooksInThatNoColumnShows(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.ID),
			table.NewTextColumn(&s.Title).Searchable(),
			table.NewTextColumn(&s.Status).Searchable().VisibleFor(admins),
		).Searchable(&s.ID, &s.Words, &s.Writer.Name)
	})
	if err != nil {
		t.Fatal(err)
	}
	for admin, want := range map[bool][]string{
		true:  {"Title", "Status", "Words", "Writer name"},
		false: {"Title", "Words", "Writer name"},
	} {
		list, hidden, err := bound.For(auth.WithUser(t.Context(), &member{ID: 1, Admin: admin}))
		if err != nil {
			t.Fatal(err)
		}
		if declared := bind.SearchLabels(list.Withheld(hidden).Table(bound.Schema), bind.SearchNames(t.Context(), list.UnshownSearch)); declared.Searchable == nil || !slices.Equal(declared.SearchLabels, want) {
			t.Errorf("admin=%v searches %v, labelled %v", admin, declared.Searchable, declared.SearchLabels)
		}
	}
}

func TestAUserWhoMayNotSeeTheSearchedColumnsHasNoSearch(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title), table.NewTextColumn(&s.Status).Searchable().VisibleFor(admins))
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, admin := range []bool{false, true} {
		list, hidden, err := bound.For(auth.WithUser(t.Context(), &member{ID: 1, Admin: admin}))
		if err != nil {
			t.Fatal(err)
		}
		if declared := list.Withheld(hidden).Table(bound.Schema); (declared.Searchable != nil) != admin || declared.SearchLabels != nil {
			t.Errorf("admin=%v searches %v, labelled %v", admin, declared.Searchable, declared.SearchLabels)
		}
	}
}

func TestACellLinksOnlyToASafeURL(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.Status).URLFunc(func(_ context.Context, s *story) (string, error) { return s.Title, nil }).OpenURLInNewTab(),
			table.NewTextColumn(&s.PublishedAt).Time(),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := string(bound.Schema.Columns[1].Props["format"]); got != `"time"` {
		t.Errorf("the time column's format is %s, not \"time\"", got)
	}
	for url, linked := range map[string]bool{"https://example.com/status": true, "/admin/posts/1": true, "javascript:alert(1)": false, "": false} {
		state, err := bound.Cells[0].State(t.Context(), &story{Title: url})
		if err != nil {
			t.Fatal(err)
		}
		if got := state != nil && state.URL != nil && *state.URL == url; got != linked {
			t.Errorf("a cell links to %q: %v, not %v", url, got, linked)
		}
	}
}

func TestAnImageLinksToTheURLOfItsRecord(t *testing.T) {
	title := func(_ context.Context, s *story) (string, error) { return s.Title, nil }
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewImageColumn(&s.Title).Alt("Cover").URLFunc(title).OpenURLInNewTab())
	})
	if err != nil {
		t.Fatal(err)
	}
	for url, linked := range map[string]bool{"https://example.com/cover": true, "javascript:alert(1)": false, "": false} {
		state, err := bound.Cells[0].State(t.Context(), &story{Title: url})
		if err != nil {
			t.Fatal(err)
		}
		if got := state != nil && state.URL != nil && *state.URL == url; got != linked {
			t.Errorf("an image links to %q: %v, not %v", url, got, linked)
		}
	}
	for problem, build := range map[string]func(s *story) *table.ImageColumn{
		"drop Openable or URLFunc": func(s *story) *table.ImageColumn {
			return table.NewImageColumn(&s.Title).Alt("Cover").Disk("public").Openable().URLFunc(title)
		},
		"call Alt in place of Decorative": func(s *story) *table.ImageColumn {
			return table.NewImageColumn(&s.Title).Decorative().URLFunc(title)
		},
	} {
		if _, err := bindTable(t, func(s *story) *table.Table { return table.New(build(s)) }); err == nil || !strings.Contains(err.Error(), problem) {
			t.Errorf("the table binds with %v, which doesn't say %q", err, problem)
		}
	}
}

func TestARowLinksWhereItsTableSays(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).RecordURLFunc(func(_ context.Context, s *story) (string, error) { return "/blog/" + s.Title, nil })
	})
	if err != nil {
		t.Fatal(err)
	}
	if got, err := bound.RecordURL(t.Context(), &story{Title: "hello"}); err != nil || got != "/blog/hello" {
		t.Errorf("the row links to %q", got)
	}
	bound, err = bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).WithoutRecordURL()
	})
	if err != nil {
		t.Fatal(err)
	}
	if got, err := bound.RecordURL(t.Context(), &story{Title: "hello"}); err != nil || got != "" {
		t.Errorf("an unlinked row links to %q", got)
	}
}

type featureStory struct{}

func TestATableSearchesAndSortsThroughItsOwnFunctionsAndTintsItsRows(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).
			SearchFunc(func(_ context.Context, query *model.Builder[story], _ *writer, search string) (*model.Builder[story], error) {
				return query.WhereEq("title", search), nil
			}).
			SearchOnBlur().
			Searchable(&s.Writer.Name).
			DefaultSortBy(table.NewNamedSort("newest_first", table.SortDirectionDesc).
				OrderFunc(func(query *model.Builder[story], _ table.SortDirection) *model.Builder[story] { return query })).
			RecordColorFunc(func(s *story) schema.Color {
				if s.Featured {
					return schema.ColorWarning
				}
				return ""
			}).
			EmptyStateAction[featureStory]().
			EmptyState("forge-empty-desk", map[string]string{"desk": "news"})
	})
	if err != nil {
		t.Fatal(err)
	}
	got := bound.Schema
	if got.Searchable == nil || got.SearchOnBlur == nil || got.DefaultSort == nil || got.DefaultSort.Column != "newest_first" || !got.DefaultSort.Descending {
		t.Errorf("the table is %+v", got)
	}
	if got.EmptyStateComponent == nil || got.EmptyStateComponent.Component != "forge-empty-desk" || string(got.EmptyStateComponent.Props) != `{"desk":"news"}` {
		t.Errorf("the empty state is %+v", got.EmptyStateComponent)
	}
	if bound.SearchQuery == nil || len(bound.SearchRelated) != 1 || bound.SearchRelated[0].Column != "name" {
		t.Errorf("the list searches %+v and %+v", bound.SearchQuery, bound.SearchRelated)
	}
	if got.SearchLabels == nil || len(got.SearchLabels) > 0 || bound.UnshownSearch != nil {
		t.Errorf("a search through a function names %v, then %v", got.SearchLabels, bound.UnshownSearch)
	}
	if _, ok := bound.NamedSorts["newest_first"]; !ok || !slices.Contains(bound.Sortable, "newest_first") {
		t.Errorf("the list sorts by %v, with %v", bound.Sortable, bound.NamedSorts)
	}
	if color := bound.RecordColor(&story{Featured: true}); color != schema.ColorWarning {
		t.Errorf("a featured story's row is %q", color)
	}
	if len(bound.EmptyStateActions) != 1 || bound.EmptyStateActions[0] != reflect.TypeFor[featureStory]() {
		t.Errorf("the empty state offers %v", bound.EmptyStateActions)
	}

	for want, build := range map[string]func(s *story) *table.Table{
		"orders by soonest, which has no function: give it one with OrderFunc": func(s *story) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).DefaultSortBy(table.NewNamedSort("soonest", table.SortDirectionAsc))
		},
		"searches through its SearchFunc, which leaves its search mode unused": func(s *story) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).SearchMode(schema.SearchModeTrigram).
				SearchFunc(func(_ context.Context, query *model.Builder[story], _ *writer, _ string) (*model.Builder[story], error) {
					return query, nil
				})
		},
		"reads its search vector in a full-text search alone": func(s *story) *table.Table {
			return table.New(table.NewTextColumn(&s.Title).Searchable()).SearchMode(schema.SearchModeTrigram).SearchVector()
		},
		"the table pages by cursor, which can't sort by soonest": func(s *story) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).CursorPaginate().DefaultSortBy(table.NewNamedSort("soonest", table.SortDirectionAsc).
				OrderFunc(func(query *model.Builder[story], _ table.SortDirection) *model.Builder[story] { return query }))
		},
		"the table's RecordColorFunc reads a *writer": func(s *story) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).RecordColorFunc(func(*writer) schema.Color { return "" })
		},
		"the table's RecordURLFunc reads a *writer": func(s *story) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).RecordURLFunc(func(_ context.Context, _ *writer) (string, error) { return "", nil })
		},
		"the props of the table's empty state, forge-empty-desk, don't encode as JSON": func(s *story) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).EmptyState("forge-empty-desk", func() {})
		},
	} {
		if _, err := bindTable(t, build); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the error doesn't say %q: %v", want, err)
		}
	}
}
