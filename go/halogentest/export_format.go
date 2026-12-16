package halogentest

import (
	"encoding/json/v2"
	"io"
	"iter"
	"slices"
	"sync"
	"testing"

	"halogenhq.dev/halogen/export"
)

// FakeExportFormat is an export format for a test of a panel whose export offers a host's or a
// plugin's export.Format: its file is a line of JSON for each row, the list of its cells' texts,
// which streams as it is written. It records the headers and the rows of each file that it wrote,
// which its assertions read:
//
//	lines := halogentest.NewFakeExportFormat("json-lines", "jsonl")
//	// The resource's export offers export.New().Formats(export.CSV{}, lines).
//
//	halogentest.Export(admin, "/admin/subscribers", halogentest.ExportChoice{Format: "json-lines"}).AssertOK()
//	lines.AssertWrote(t, []string{"Email", "Name"}, 3)
type FakeExportFormat struct {
	id, extension string
	mu            sync.Mutex
	files         []*writtenFile
}

type writtenFile struct {
	headers []string
	rows    int
}

// NewFakeExportFormat returns a format whose ID is id, which the dialog names by it, and whose
// files end in extension.
func NewFakeExportFormat(id, extension string) *FakeExportFormat {
	return &FakeExportFormat{id: id, extension: extension}
}

// ID returns the format's ID.
func (f *FakeExportFormat) ID() string { return f.id }

// Label returns the format's ID.
func (f *FakeExportFormat) Label() string { return f.id }

// Extension returns the format's extension.
func (f *FakeExportFormat) Extension() string { return f.extension }

// ContentType returns application/octet-stream.
func (f *FakeExportFormat) ContentType() string { return "application/octet-stream" }

// IsStreamed reports true: the file streams while the records are read.
func (f *FakeExportFormat) IsStreamed() bool { return true }

// Write records the file and writes a line for each row.
func (f *FakeExportFormat) Write(w io.Writer, headers []string, _ []bool, rows iter.Seq2[[]export.Cell, error]) error {
	file := &writtenFile{headers: slices.Clone(headers)}
	f.mu.Lock()
	f.files = append(f.files, file)
	f.mu.Unlock()
	for cells, err := range rows {
		if err != nil {
			return err
		}
		texts := make([]string, 0, len(cells))
		for _, cell := range cells {
			texts = append(texts, cell.Text)
		}
		line, err := json.Marshal(texts)
		if err != nil {
			return err
		}
		if _, err := w.Write(append(line, '\n')); err != nil {
			return err
		}
		f.mu.Lock()
		file.rows++
		f.mu.Unlock()
	}

	return nil
}

func (f *FakeExportFormat) written() []writtenFile {
	f.mu.Lock()
	defer f.mu.Unlock()
	files := make([]writtenFile, 0, len(f.files))
	for _, file := range f.files {
		files = append(files, *file)
	}

	return files
}

// AssertWrote checks that the format wrote a file of the columns whose headers are headers, in
// their order, and of rows rows.
func (f *FakeExportFormat) AssertWrote(t testing.TB, headers []string, rows int) {
	t.Helper()
	files := f.written()
	if !slices.ContainsFunc(files, func(file writtenFile) bool { return slices.Equal(file.headers, headers) && file.rows == rows }) {
		t.Errorf("the export format %s wrote no file of %d rows of the columns %q, but wrote %+v", f.id, rows, headers, files)
	}
}

// AssertNothingWritten checks that the format wrote no file.
func (f *FakeExportFormat) AssertNothingWritten(t testing.TB) {
	t.Helper()
	if files := f.written(); len(files) > 0 {
		t.Errorf("the export format %s wrote %+v", f.id, files)
	}
}
