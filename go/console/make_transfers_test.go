package console

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

const postResource = `package admin

func Posts() *Resource[models.Post] {
	return panels.NewResource[models.Post]().
		Form(func(p *models.Post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title).Required(),
				form.NewHidden(&p.Body),
				publishing(p),
			)
		}).
		Infolist(func(p *models.Post) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&p.DueOn))
		})
}

func publishing(p *models.Post) *form.Section {
	return form.NewSection("Publishing").Schema(
		form.NewSelect(&p.AuthorID).Relationship(&p.Author, "name").Searchable(),
		form.NewDatePicker(&p.DueOn),
		form.NewTextInput(&p.Title),
	)
}
`

func TestTheImporterStubWritesAColumnForEachFieldOfTheForm(t *testing.T) {
	models := map[string]modelStruct{"Post": {fields: []modelField{
		{name: "ID", column: "id", goType: "int64"},
		{name: "Title", column: "title", goType: "string"},
		{name: "Body", column: "content", goType: "string"},
		{name: "DueOn", column: "due_on", goType: "*date.Date"},
		{name: "AuthorID", column: "author_id", goType: "int64", hasDefault: true},
		{name: "Author", column: "author", goType: "Author", relation: "belongs_to"},
	}}}
	dir := t.TempDir()
	file := filepath.Join(dir, "posts.go")
	var data map[string]any
	for _, resource := range []string{"*halogen.Resource[models.Post, models.User]", "*Resource[models.Post]"} {
		if err := os.WriteFile(file, []byte(strings.Replace(postResource, "*Resource[models.Post]", resource, 1)), 0o644); err != nil {
			t.Fatal(err)
		}
		var err error
		if data, err = importerData(models, "Post", dir); err != nil {
			t.Fatalf("a resource of the type %s: %v", resource, err)
		}
	}
	data["Package"], data["Module"] = "admin", "app"
	source, err := render(t.TempDir(), "importer.go.stub", data)
	if err != nil {
		t.Fatal(err)
	}
	// The hidden body keeps its value, and the infolist's entry writes
	// nothing.
	want := "\treturn imports.New(\n" +
		"\t\timports.NewColumn(&p.Title).RequiredMapping(),\n" +
		"\t\timports.NewRelationshipColumn(&p.Author, \"name\"),\n" +
		"\t\timports.NewColumn(&p.DueOn),\n" +
		"\t)\n"
	if !strings.Contains(string(source), "func PostImport(p *models.Post) *imports.Importer {") || !strings.Contains(string(source), want) {
		t.Errorf("the import is:\n%s", source)
	}

	if _, err := importerData(models, "Author", dir); err == nil || !strings.Contains(err.Error(), "declares no Author struct") {
		t.Errorf("an unknown model is %v", err)
	}
	models["Author"] = modelStruct{fields: []modelField{{name: "Name", column: "name", goType: "string"}}}
	if _, err := importerData(models, "Author", dir); err == nil || !strings.Contains(err.Error(), "make:halogen-resource Author") {
		t.Errorf("a model without a resource is %v", err)
	}
}

func TestTheExporterStubExportsTheTableOrWithGenerateTheModelsColumns(t *testing.T) {
	models := map[string]modelStruct{"Post": {fields: []modelField{
		{name: "ID", column: "id"},
		{name: "Title", column: "title"},
		{name: "CreatedAt", column: "created_at"},
		{name: "Notes", column: "notes", hidden: true},
		{name: "Author", column: "author", relation: "belongs_to"},
	}}}
	for _, generate := range []bool{false, true} {
		data, err := exporterData(models, "Post", generate)
		if err != nil {
			t.Fatal(err)
		}
		data["Package"], data["Module"], data["Workbook"] = "admin", "app", generate
		source, err := render(t.TempDir(), "exporter.go.stub", data)
		if err != nil {
			t.Fatal(err)
		}
		want := []string{"func PostExport(p *models.Post) *export.Exporter {", "return export.New()"}
		if generate {
			want = []string{"export.NewColumn(&p.Title),\n\t).Formats(xlsx.Workbook{}, export.CSV{})", `"halogenhq.dev/halogen/export/xlsx"`}
		}
		for _, line := range want {
			if !strings.Contains(string(source), line) {
				t.Errorf("the export doesn't hold %s:\n%s", line, source)
			}
		}
		if strings.Contains(string(source), "CreatedAt") || strings.Contains(string(source), "&p.ID") {
			t.Errorf("the export writes the columns that the database fills:\n%s", source)
		}
		if strings.Contains(string(source), "Notes") {
			t.Errorf("the export writes a column that the model keeps out of JSON:\n%s", source)
		}
	}
}
