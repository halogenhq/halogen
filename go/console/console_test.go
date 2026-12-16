package console

import (
	"os"
	"path/filepath"
	"reflect"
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
	if titleColumn(read["Author"]) != "name" {
		t.Errorf("the author's title is %q", titleColumn(read["Author"]))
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
		"Label":    "post",
		"Fields":   []string{"form.NewTextInput(&p.Title).Required()"},
		"Columns":  []string{"table.NewTextColumn(&p.Title).Searchable().Sortable()"},
	})
	if err != nil {
		t.Fatal(err)
	}
	// A resource boots only with every ability its pages need.
	for _, want := range []string{"func Posts() *Resource[models.Post] {", "return panels.NewResource[models.Post]().", "form.NewTextInput(&p.Title).Required(),", "ViewAny: func() auth.Ability[models.User] { return everyone },", "Delete:  each,"} {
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
	out := generateFrom(read, read["User"], columns, map[string]bool{"email": true})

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

func TestTheRelationManagerStubRendersGoForEachRelation(t *testing.T) {
	read := map[string]modelStruct{
		"Author": {fields: []modelField{
			{name: "Posts", column: "posts", goType: "Post", relation: "has_many"},
			{name: "Tags", column: "tags", goType: "Tag", relation: "belongs_to_many"},
			{name: "Editor", column: "editor", goType: "Author", relation: "belongs_to"},
		}},
		"Post": {fields: []modelField{{name: "ID", column: "id"}, {name: "Headline", column: "title"}}},
		"Tag":  {fields: []modelField{{name: "ID", column: "id"}}},
	}
	for relation, want := range map[string][]string{
		"Posts": {
			"func AuthorPosts() *halogen.RelationManager[models.Author, models.Post, models.User]",
			"return &r.Headline",
			"RecordActions(action.NewEditAction(), action.NewDeleteAction())",
		},
		// A tag has no title to pick it by, so the manager attaches none.
		"Tags": {
			`table.NewTextColumn(&r.ID).Label("ID").Sortable()`,
			"RecordActions(action.NewEditAction(), action.NewDetachAction())",
			"ToolbarActions(action.NewDetachBulkAction())",
		},
	} {
		data, err := relationManagerData(read, "Author", relation)
		if err != nil {
			t.Fatal(err)
		}
		data["Package"], data["Module"] = "admin", "app"
		source, err := render(t.TempDir(), "relation_manager.go.stub", data)
		if err != nil {
			t.Fatal(err)
		}
		for _, line := range want {
			if !strings.Contains(string(source), line) {
				t.Errorf("the %s manager doesn't hold %s:\n%s", relation, line, source)
			}
		}
		if relation == "Tags" && strings.Contains(string(source), "NewAttachAction") {
			t.Errorf("the Tags manager attaches tags it can't show:\n%s", source)
		}
	}
	if _, err := relationManagerData(read, "Author", "Editor"); err == nil || !strings.Contains(err.Error(), "isn't a has_many or a belongs_to_many relation") {
		t.Errorf("a belongs_to manager is %v", err)
	}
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
