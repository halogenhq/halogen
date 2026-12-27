package console

import (
	"cmp"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/db"
)

const models = `package models

import (
	"time"

	"go.laravel.com/date"
)

type Post struct {
	ID        int64      ` + "`json:\"id\"`" + `
	Title     string     ` + "`json:\"title\"`" + `
	Body      string     ` + "`json:\"body\" db:\"content\"`" + `
	Secret    string     ` + "`json:\"-\" db:\"-\"`" + `
	DueOn     *date.Date ` + "`json:\"due_on\"`" + `
	CreatedAt time.Time  ` + "`json:\"created_at\"`" + `
	AuthorID  int64      ` + "`json:\"author_id\"`" + `
	Author    *Author    ` + "`json:\"author,omitzero\" model:\"belongs_to\"`" + `
	Editor    *Author    ` + "`json:\"editor,omitzero\" model:\"belongs_to,foreign_key=editor_ref\"`" + `
}

type Author struct {
	ID   int64  ` + "`json:\"id\"`" + `
	Name string ` + "`json:\"name\"`" + `
}

func (Author) TableName() string { return "staff" }
`

func TestTheModelsAreReadAsLaravelForGoMapsThem(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "post.go"), []byte(models), 0o644); err != nil {
		t.Fatal(err)
	}
	read, err := readModels(dir)
	if err != nil {
		t.Fatal(err)
	}
	if read["Post"].table != "posts" || read["Author"].table != "staff" {
		t.Errorf("the tables are %q and %q", read["Post"].table, read["Author"].table)
	}
	var columns []string
	for _, field := range read["Post"].fields {
		columns = append(columns, field.column)
	}
	want := []string{"id", "title", "content", "due_on", "created_at", "author_id", "author", "editor"}
	if !reflect.DeepEqual(columns, want) {
		t.Errorf("the columns are %v, not %v", columns, want)
	}
	fields := read["Post"].fields
	author, editor := fields[len(fields)-2], fields[len(fields)-1]
	if author.relation != "belongs_to" || author.foreignKey != "author_id" || author.goType != "Author" || editor.foreignKey != "editor_ref" {
		t.Errorf("the relationships are %+v and %+v", author, editor)
	}
	if title, _ := read["Author"].titleField(); title.name != "Name" {
		t.Errorf("the author's title is %q", title.name)
	}
}

func TestATextColumnIsATextareaOrAnInputBoundedByItsLength(t *testing.T) {
	tests := []struct {
		column, kind, input, tableColumn string
	}{
		{"title", "character varying(120)", "form.NewTextInput(&p.Title).MaxLength(120)", "table.NewTextColumn(&p.Title).Searchable().Sortable()"},
		{"title", "varchar(255)", "form.NewTextInput(&p.Title).MaxLength(255)", "table.NewTextColumn(&p.Title).Searchable().Sortable()"},
		{"title", "text", "form.NewTextarea(&p.Title)", ""},
		{"email", "varchar(255)", "form.NewTextInput(&p.Title).Email().MaxLength(255)", "table.NewTextColumn(&p.Title).Searchable().Sortable()"},
	}
	for _, test := range tests {
		input, column := textField("&p.Title", test.column, db.ColumnInfo{Name: test.column, Type: test.kind})
		if input != test.input || column != test.tableColumn {
			t.Errorf("a %s %s is %q and %q", test.kind, test.column, input, column)
		}
	}
}

func TestThePanelStubRendersGo(t *testing.T) {
	source, err := render(t.TempDir(), "panel.go.stub", map[string]string{
		"Package":      "admin",
		"ID":           "admin",
		"Title":        "admin",
		"Module":       "app",
		"Renderer":     "example.com/renderer",
		"RendererName": "renderer",
	})
	if err != nil {
		t.Fatal(err)
	}
	// The panel admits nobody outside local development and tests until the
	// application writes its own rule.
	for _, want := range []string{"package admin", `"app/models"`, "var panels = halogen.For[models.User]()", "Resource[M any] = halogen.Resource[M, models.User]", `halogen.NewPanel("admin", viewPanel)`, "Renderer(renderer.New())", "case config.Local, config.Testing:\n\t\t\treturn nil\n\t\tdefault:\n\t\t\treturn auth.Deny("} {
		if !strings.Contains(string(source), want) {
			t.Errorf("the panel doesn't hold %s:\n%s", want, source)
		}
	}
}

func TestTheResourceStubRendersGo(t *testing.T) {
	source, err := render(t.TempDir(), "resource.go.stub", map[string]any{
		"Package":  "admin",
		"Module":   "app",
		"Model":    "Post",
		"Function": "Posts",
		"Var":      "post",
		"Label":    "post",
		"Fields":   []string{"form.NewTextInput(&p.Title).Required()"},
		"Columns":  []string{"table.NewTextColumn(&p.Title).Searchable().Sortable()"},
	})
	if err != nil {
		t.Fatal(err)
	}
	// A resource boots only with every ability its pages need.
	for _, want := range []string{"func Posts() *Resource[models.Post] {", "return panels.NewResource[models.Post]().", "Form(postForm).\n\t\tTable(postTable)\n}", "func postForm(p *models.Post) *form.Form {", "form.NewTextInput(&p.Title).Required(),", "ViewAny: policies.ViewAnyPost,", "Delete:  policies.DeletePost,"} {
		if !strings.Contains(string(source), want) {
			t.Errorf("the resource doesn't hold %s:\n%s", want, source)
		}
	}
}

func TestGenerateLeavesOutWhatThePanelCantHold(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "user.go"), []byte(`package models

type User struct {
	ID            int64          `+"`json:\"id\"`"+`
	Email         string         `+"`json:\"email\"`"+`
	Password      string         `+"`json:\"-\"`"+`
	RememberToken *string        `+"`json:\"-\"`"+`
	Notes         string         `+"`json:\"-\"`"+`
	Location      geometry.Point `+"`json:\"location\"`"+`
}
`), 0o644); err != nil {
		t.Fatal(err)
	}
	read, err := readModels(dir)
	if err != nil {
		t.Fatal(err)
	}
	columns := map[string]db.ColumnInfo{"id": {Name: "id", Type: "bigint", AutoIncrement: true}}
	for _, column := range []string{"email", "password", "remember_token", "notes", "location"} {
		columns[column] = db.ColumnInfo{Name: column, Type: "varchar(255)"}
	}
	out := generate(read, read["User"], tableInfo{columns: columns, unique: map[string]bool{"email": true}}, resources{}, "p", "")

	if want := []string{"form.NewTextInput(&p.Email).Email().MaxLength(255).Required().Unique()"}; !reflect.DeepEqual(out.fields, want) {
		t.Errorf("the form's fields are %v, not %v", out.fields, want)
	}
	if want := []string{`table.NewTextColumn(&p.ID).Label("ID").Sortable()`, "table.NewTextColumn(&p.Email).Searchable().Sortable()"}; !reflect.DeepEqual(out.columns, want) {
		t.Errorf("the table's columns are %v, not %v", out.columns, want)
	}
	var skipped []string
	for _, column := range out.skipped {
		skipped = append(skipped, column.column)
	}
	// The framework alone writes a remember token, so nobody misses it.
	if want := []string{"password", "notes", "location"}; !reflect.DeepEqual(skipped, want) {
		t.Errorf("the command names %v as left out, not %v", skipped, want)
	}
}

func TestTheActionStubRendersGo(t *testing.T) {
	for _, data := range []map[string]any{
		{"Bulk": false, "Input": true, "InputType": "PublishInput"},
		{"Bulk": true, "Input": false, "InputType": "struct{}"},
	} {
		data["Package"], data["Module"], data["Action"], data["Model"], data["Label"] = "admin", "app", "Publish", "Post", "post"
		source, err := render(t.TempDir(), "action.go.stub", data)
		if err != nil {
			t.Fatal(err)
		}
		for _, want := range []string{"func (Publish) Authorize(ctx context.Context, user *models.User, record *models.Post) error", "policies.UpdatePost(record)(ctx, user)"} {
			if !strings.Contains(string(source), want) {
				t.Errorf("the action doesn't hold %s:\n%s", want, source)
			}
		}
	}
}

// Ship stands for an application whose package has each kind of column that the generator chooses a field for.
const ship = `package models

type Status string

const (
	StatusDraft     Status = "draft"
	StatusInTransit Status = "in_transit"
)

func (s Status) Label() string { return string(s) }

type Size string

const (
	SizeSmall Size = "s"
	sizeNone  Size = ""
)

type Flag string

const (
	FlagA Flag = "a"
	FlagB Flag = "b"
	FlagC Flag = "c"
	FlagD Flag = "d"
	FlagE Flag = "e"
	FlagF Flag = "f"
	FlagG Flag = "g"
)

func (f Flag) Label() i18n.Label { return words.Label(string(f)) }

type Shade string

type Port struct {
	ID   int64
	Name string
}

type ShipPort struct {
	ID int64
}

type Crew struct {
	ID     int64
	ShipID int64
	Rank   int32
	Size   *Size
}

type Entry struct {
	ID           int64
	Note         string
	LoggableType string
	LoggableID   int64
}

type Ship struct {
	ID        string
	PortID    int64
	Status    Status
	Size      *Size
	Statuses  db.JSON[[]Status]
	Flags     *db.JSON[[]Flag]
	Tags      db.JSON[[]string]
	Papers    db.JSON[map[string]string]
	Log       db.JSON[[][2]string]
	Summary   *db.JSON[map[string]any]
	Location  *db.JSON[map[string]any]
	Crates    db.JSON[[]Port]
	Shades    db.JSON[[]Shade]
	SailsAt   string
	Docked    bool
	Leased    bool ` + "`db:\",default\"`" + `
	Crewed    bool ` + "`db:\",default\"`" + `
	Insured   *bool
	Length    float64
	Decks     int32
	Port      *Port  ` + "`model:\"belongs_to\"`" + `
	Crew      []Crew ` + "`model:\"has_many\"`" + `
	Ports     []Port ` + "`model:\"belongs_to_many\"`" + `
	Entries   []Entry ` + "`model:\"morph_many,name=loggable\"`" + `
	Cargo     []Crew ` + "`model:\"has_many_through,through=crew.cargo\"`" + `
	Pennants  []Port ` + "`model:\"morph_to_many,name=pennantable\"`" + `
}
`

func readShip(t *testing.T) map[string]modelStruct {
	t.Helper()
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "ship.go"), []byte(ship), 0o644); err != nil {
		t.Fatal(err)
	}
	read, err := readModels(dir)
	if err != nil {
		t.Fatal(err)
	}

	return read
}

// Each column takes a nullable bigint, but the ones that name their type.
func tableOf(model modelStruct, kinds map[string]string) tableInfo {
	table := tableInfo{columns: map[string]db.ColumnInfo{}}
	for _, field := range model.fields {
		if field.relation == "" {
			table.columns[field.column] = db.ColumnInfo{Name: field.column, Type: cmp.Or(kinds[field.column], "bigint"), Nullable: strings.HasPrefix(field.goType, "*")}
		}
	}

	return table
}

func TestEachKindOfColumnTakesItsFieldItsColumnAndItsFilter(t *testing.T) {
	read := readShip(t)
	ships := tableOf(read["Ship"], map[string]string{"sails_at": "time(0) without time zone"})
	for name, value := range map[string]string{"docked": "false", "leased": "0", "crewed": "true"} {
		column := ships.columns[name]
		column.Default = &value
		ships.columns[name] = column
	}
	out := generate(read, read["Ship"], ships, resources{models: []string{"Port"}}, "p", "")

	if want := []string{
		`form.NewSelect(&p.PortID).Relationship(&p.Port, &p.Port.Name).Searchable().Required()`,
		"form.NewSelect(&p.Status).EnumOptions(models.StatusDraft, models.StatusInTransit).Required()",
		`form.NewSelect(&p.Size).Options(form.Option(string(models.SizeSmall), "Small"))`,
		"form.NewCheckboxList(&p.Statuses).EnumOptions(models.StatusDraft, models.StatusInTransit)",
		"form.NewSelect(&p.Flags).Multiple().EnumOptions(\nmodels.FlagA,\nmodels.FlagB,\nmodels.FlagC,\nmodels.FlagD,\nmodels.FlagE,\nmodels.FlagF,\nmodels.FlagG,\n)",
		"form.NewTagsInput(&p.Tags)",
		"form.NewKeyValue(&p.Papers)",
		"form.NewKeyValue(&p.Log)",
		"form.NewRichEditor(&p.Summary)",
		"form.NewTimePicker(&p.SailsAt).Required()",
		"form.NewCheckbox(&p.Docked).Default(false)",
		"form.NewCheckbox(&p.Leased)",
		"form.NewCheckbox(&p.Crewed).Default(true)",
		"form.NewSelect(&p.Insured).Boolean()",
		"form.NewTextInput(&p.Length).Required()",
		"form.NewTextInput(&p.Decks).Required()",
	}; !slices.Equal(out.fields, want) {
		t.Errorf("the form's fields are\n%s", strings.Join(out.fields, "\n"))
	}
	if want := []string{
		`table.NewTextColumn(&p.ID).Label("ID").Sortable()`,
		`table.NewTextColumn(&p.Port.Name).Label("Port")`,
		"table.NewTextColumn(&p.Status).Badge().Sortable().EnumLabels(models.StatusDraft, models.StatusInTransit)",
		`table.NewTextColumn(&p.Size).Badge().Sortable().Labels(table.ValueLabel(models.SizeSmall, "Small"))`,
		"table.NewTextColumn(&p.Tags).Badge()",
		"table.NewTextColumn(&p.SailsAt).Sortable()",
		"table.NewIconColumn(&p.Docked).Boolean().Sortable()",
		"table.NewIconColumn(&p.Leased).Boolean().Sortable()",
		"table.NewIconColumn(&p.Crewed).Boolean().Sortable()",
		"table.NewIconColumn(&p.Insured).Boolean().Sortable()",
		"table.NewTextColumn(&p.Length).Numeric(2).Sortable()",
		"table.NewTextColumn(&p.Decks).Numeric(0).Sortable()",
	}; !slices.Equal(out.columns, want) {
		t.Errorf("the table's columns are\n%s", strings.Join(out.columns, "\n"))
	}
	if want := []string{
		`table.NewRelationshipSelectFilter(&p.Port, &p.Port.Name).Searchable()`,
		"table.NewSelectFilter(&p.Status).EnumOptions(models.StatusDraft, models.StatusInTransit)",
		`table.NewSelectFilter(&p.Size).Options(form.Option(string(models.SizeSmall), "Small"))`,
		"table.NewTernaryFilter(&p.Docked)",
		"table.NewTernaryFilter(&p.Leased)",
		"table.NewTernaryFilter(&p.Crewed)",
	}; !slices.Equal(out.filters, want) {
		t.Errorf("the table's filters are\n%s", strings.Join(out.filters, "\n"))
	}
	alone := generate(read, read["Ship"], ships, resources{}, "p", "")
	if alone.fields[0] != "form.NewTextInput(&p.PortID).Required()" || slices.Contains(alone.filters, out.filters[0]) || !slices.Equal(alone.columns, out.columns) {
		t.Errorf("without a resource of the ports, the form's fields are\n%s\nand the filters\n%s", strings.Join(alone.fields, "\n"), strings.Join(alone.filters, "\n"))
	}
	if want := (unlistedKey{"port_id", "Port", "form.NewSelect(&p.PortID).Relationship(&p.Port, &p.Port.Name).Searchable()", out.filters[0]}); len(out.unlisted) != 0 || !slices.Equal(alone.unlisted, []unlistedKey{want}) {
		t.Errorf("the command names %+v", alone.unlisted)
	}
	if want := []skippedColumn{
		{"location", "the generator writes no field for JSON of the type map[string]any, so add one by hand"},
		{"crates", "the generator writes no field for a list of Port, so add one by hand, such as a Repeater of its fields"},
		{"shades", "the generator writes no field for JSON of the type []Shade, so add one by hand"},
	}; !slices.Equal(out.skipped, want) {
		t.Errorf("the command leaves out %v", out.skipped)
	}
}

func TestTheRelationManagerStubRendersGoForEachRelation(t *testing.T) {
	read := readShip(t)
	for relation, want := range map[string][]string{
		"Crew": {
			"func ShipCrew() *halogen.RelationManager[models.Ship, models.Crew, models.User]",
			"return form.New()",
			`table.NewTextColumn(&r.ID).Label("ID").Sortable(),`,
			"RecordActions(action.NewEditAction(), action.NewDeleteAction())",
		},
		// The ShipPort resource's function is ShipPorts.
		"Ports": {
			"func ShipPortsManager() *halogen.RelationManager[models.Ship, models.Port, models.User]",
			"return &r.Name",
			"HeaderActions(action.NewCreateAction(), action.NewAttachAction())",
			"RecordActions(action.NewEditAction(), action.NewDetachAction())",
			"ToolbarActions(action.NewDetachBulkAction())",
		},
	} {
		manager, err := newRelationManager(t.Context(), read, "Ship", relation, resources{}, false)
		if err != nil {
			t.Fatal(err)
		}
		assertRenders(t, manager, want...)
	}

	crew, err := newRelationManager(t.Context(), read, "Ship", "Crew", resources{}, false)
	if err != nil {
		t.Fatal(err)
	}
	crew.body = generate(read, read["Crew"], tableOf(read["Crew"], nil), resources{}, "r", "ship_id")
	source := assertRenders(t, crew,
		"form.NewTextInput(&r.Rank).Required(),",
		"table.NewTextColumn(&r.Rank).Numeric(0).Sortable(),",
		").Filters(\n\t\t\t\ttable.NewSelectFilter(&r.Size)",
	)
	if strings.Contains(source, "ShipID") {
		t.Errorf("the manager writes the key that its relation fills in:\n%s", source)
	}

	// A crew member has no title to pick them by, so a manager of many attaches none.
	crew.many = true
	if source := assertRenders(t, crew, "RecordActions(action.NewEditAction(), action.NewDetachAction())"); strings.Contains(source, "NewAttachAction") {
		t.Errorf("the manager attaches records that it can't show:\n%s", source)
	}
	if _, err := newRelationManager(t.Context(), read, "Ship", "Port", resources{}, false); err == nil || !strings.Contains(err.Error(), "isn't a relation whose records a manager lists") {
		t.Errorf("a belongs_to manager is %v", err)
	}
}

func TestAManagerOfAMorphManyOrAThroughLeavesWhatItsRelationFillsToIt(t *testing.T) {
	read := readShip(t)

	entries, err := newRelationManager(t.Context(), read, "Ship", "Entries", resources{}, false)
	if err != nil {
		t.Fatal(err)
	}
	fields := read["Ship"].fields
	filled := fields[slices.IndexFunc(fields, func(f modelField) bool { return f.name == "Entries" })].filled()
	entries.body = generate(read, read["Entry"], tableOf(read["Entry"], nil), resources{}, "r", filled...)
	source := assertRenders(t, entries, "form.NewTextInput(&r.Note)", "RecordActions(action.NewEditAction(), action.NewDeleteAction())")
	if strings.Contains(source, "Loggable") {
		t.Errorf("the manager writes the morph that its relation fills in:\n%s", source)
	}

	// The cargo reached through the crew comes with no create of its own.
	cargo, err := newRelationManager(t.Context(), read, "Ship", "Cargo", resources{}, false)
	if err != nil {
		t.Fatal(err)
	}
	if source := assertRenders(t, cargo, "RecordActions(action.NewEditAction(), action.NewDeleteAction())"); strings.Contains(source, "HeaderActions") {
		t.Errorf("a through manager creates:\n%s", source)
	}

	pennants, err := newRelationManager(t.Context(), read, "Ship", "Pennants", resources{}, false)
	if err != nil {
		t.Fatal(err)
	}
	assertRenders(t, pennants, "HeaderActions(action.NewCreateAction(), action.NewAttachAction())", "RecordActions(action.NewEditAction(), action.NewDetachAction())")
}

func assertRenders(t *testing.T, manager *relationManagerStub, wants ...string) string {
	t.Helper()
	source, err := render(t.TempDir(), "relation_manager.go.stub", manager.data("app", "admin"))
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range wants {
		if !strings.Contains(string(source), want) {
			t.Errorf("the %s manager doesn't hold %s:\n%s", manager.relation, want, source)
		}
	}

	return string(source)
}

func TestTheModulePathComesFromGoMod(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte("// The shop.\nmodule example.com/shop\n\ngo 1.27\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if path, err := modulePath(dir); err != nil || path != "example.com/shop" {
		t.Errorf("the module path is %q, %v", path, err)
	}
}
