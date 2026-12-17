package halogen

import (
	"errors"
	"io"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/storage"

	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/internal/bind"
)

// A part outgrows what the disk reads into memory at once once its rows hold long texts.
func TestAQueuedExportReadsPartsOfAnySizeBackInTheirOrder(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{}, laraveltest.FakeDisk("local"))
	ctx, disk := client.Context(), client.Disk("local").Disk
	run := queuedExport{ID: "01KCB4Q4ZQ0000000000000000", Origin: origin{Panel: "admin", Resource: "posts", Owner: "7"}, Columns: []string{"id", "content"}, Ranges: 3}
	article := strings.Repeat("Phở, \"tái\" ", storage.MaxGet/20)
	parts := [][][]bind.ExportCell{
		{{{Text: "3", IsNumber: true}, {Text: article}}, {{Text: "1", IsNumber: true}, {Text: article}}},
		{},
		{{{Text: "2", IsNumber: true}, {Text: "short"}}},
	}
	for i, rows := range parts {
		err := writeStored(ctx, disk, run.part(i), func(w io.Writer) error { return writePart(w, rowsOf(rows, nil)) })
		if err != nil {
			t.Fatal(err)
		}
	}
	if size, err := disk.Size(ctx, run.part(0)); err != nil || size <= storage.MaxGet {
		t.Fatalf("the first part holds %d bytes, %v", size, err)
	}

	err := writeStored(ctx, disk, "posts.csv", func(w io.Writer) error {
		return export.CSV{}.Write(w, []string{"ID", "Content"}, []bool{true, true}, run.rows(ctx, disk))
	})
	if err != nil {
		t.Fatal(err)
	}
	file, err := disk.GetWithLimit(ctx, "posts.csv", 4*storage.MaxGet)
	if err != nil {
		t.Fatal(err)
	}
	quoted := `"` + strings.ReplaceAll(article, `"`, `""`) + `"`
	if want := export.BOM + "ID,Content\r\n3," + quoted + "\r\n1," + quoted + "\r\n2,short\r\n"; string(file) != want {
		t.Errorf("the file holds %d bytes, not the %d of its rows in order", len(file), len(want))
	}
}

func TestAFileWhoseRowsFailHalfwayIsntStored(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{}, laraveltest.FakeDisk("local"))
	ctx, disk := client.Context(), client.Disk("local").Disk
	lost := errors.New("the database went away")
	run := queuedExport{ID: "01KCB4Q4ZQ0000000000000000", Origin: origin{Panel: "admin", Resource: "posts", Owner: "7"}, Columns: []string{"id"}, Ranges: 1}
	for name, write := range map[string]func(w io.Writer) error{
		"rows":  func(w io.Writer) error { return writePart(w, rowsOf([][]bind.ExportCell{{{Text: "1"}}}, lost)) },
		"part":  func(w io.Writer) error { return export.CSV{}.Write(w, []string{"ID"}, nil, run.rows(ctx, disk)) },
		"panic": func(io.Writer) error { panic("a format gave up") },
	} {
		err := writeStored(ctx, disk, "posts.csv", write)
		if err == nil || name == "rows" && !errors.Is(err, lost) {
			t.Errorf("%s: the write ends with %v", name, err)
		}
		if exists, err := disk.Exists(ctx, "posts.csv"); err != nil || exists {
			t.Errorf("%s: the file exists: %v, %v", name, exists, err)
		}
	}
}

func rowsOf(rows [][]bind.ExportCell, failure error) func(yield func([]bind.ExportCell, error) bool) {
	return func(yield func([]bind.ExportCell, error) bool) {
		for _, cells := range rows {
			if !yield(cells, nil) {
				return
			}
		}
		if failure != nil {
			yield(nil, failure)
		}
	}
}
