package export

import (
	"bufio"
	"io"
	"iter"
	"slices"

	"halogenhq.dev/halogen/internal/csvfile"
)

// CSV is a CSV file in UTF-8, which streams to the browser.
type CSV struct{}

// ID returns csv.
func (CSV) ID() string { return "csv" }

// Label returns "": the renderer names a CSV file.
func (CSV) Label() string { return "" }

// Extension returns csv.
func (CSV) Extension() string { return "csv" }

// ContentType returns text/csv in UTF-8.
func (CSV) ContentType() string { return "text/csv; charset=utf-8" }

// IsStreamed reports true: a CSV file streams while the records are read.
func (CSV) IsStreamed() bool { return true }

// Write writes the BOM, the headers' line and each row's.
func (CSV) Write(w io.Writer, headers []string, protected []bool, rows iter.Seq2[[]Cell, error]) error {
	buffered := bufio.NewWriterSize(w, 64<<10)
	if _, err := buffered.WriteString(csvfile.BOM); err != nil {
		return err
	}
	lines := csvfile.NewWriter()
	if _, err := buffered.Write(lines.Line(slices.Clone(headers), protected)); err != nil {
		return err
	}
	texts := make([]string, 0, len(headers))
	for cells, err := range rows {
		if err != nil {
			return err
		}
		texts = texts[:0]
		for _, cell := range cells {
			texts = append(texts, cell.Text)
		}
		if _, err := buffered.Write(lines.Line(texts, protected)); err != nil {
			return err
		}
	}

	return buffered.Flush()
}
