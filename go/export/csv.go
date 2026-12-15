package export

import (
	"bufio"
	"bytes"
	"encoding/csv"
	"io"
	"iter"
	"slices"
	"strings"
)

// BOM starts a CSV file, so that a spreadsheet reads it as UTF-8.
const BOM = "\ufeff"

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
	if _, err := buffered.WriteString(BOM); err != nil {
		return err
	}
	lines := newLineWriter()
	if _, err := buffered.Write(lines.line(slices.Clone(headers), protected)); err != nil {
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
		if _, err := buffered.Write(lines.line(texts, protected)); err != nil {
			return err
		}
	}

	return buffered.Flush()
}

// Line returns cells as a line of a CSV file, ended by CRLF, each cell that
// protected says so kept from running as a formula.
func Line(cells []string, protected []bool) string {
	return string(newLineWriter().line(slices.Clone(cells), protected))
}

// lineWriter writes a record at a time through encoding/csv and ends it with
// CRLF itself, since csv.Writer's UseCRLF also rewrites the line breaks
// inside the cells.
type lineWriter struct {
	buffer bytes.Buffer
	csv    *csv.Writer
}

func newLineWriter() *lineWriter {
	l := &lineWriter{}
	l.csv = csv.NewWriter(&l.buffer)

	return l
}

// line returns the line of cells, which it overwrites, until the next call.
func (l *lineWriter) line(cells []string, protected []bool) []byte {
	for i := range cells {
		if i < len(protected) && protected[i] {
			cells[i] = Protect(cells[i])
		}
	}
	l.buffer.Reset()
	// A bytes.Buffer takes every write.
	_ = l.csv.Write(cells)
	l.csv.Flush()
	l.buffer.Truncate(l.buffer.Len() - 1)
	l.buffer.WriteString("\r\n")

	return l.buffer.Bytes()
}

// Protect returns cell after a single quote when a spreadsheet would run it
// as a formula: when it starts with =, +, -, @, a tab or a carriage return,
// but a number such as -5 or +4.2.
func Protect(cell string) string {
	if cell == "" {
		return cell
	}
	switch cell[0] {
	case '+', '-':
		if isNumber(cell) {
			return cell
		}
	case '=', '@', '\t', '\r':
	default:
		return cell
	}

	return "'" + cell
}

// isNumber reports whether text is a decimal number, such as -5, +4.2 or
// 1e3.
func isNumber(text string) bool {
	unsigned := strings.TrimLeft(text[:1], "+-") + text[1:]
	mantissa, exponent, scientific := strings.Cut(unsigned, "e")
	if !scientific {
		mantissa, exponent, scientific = strings.Cut(unsigned, "E")
	}
	whole, fraction, decimal := strings.Cut(mantissa, ".")
	switch {
	case decimal && (whole == "" && fraction == "" || !digits(whole) || !digits(fraction)):
		return false
	case !decimal && (mantissa == "" || !digits(mantissa)):
		return false
	}
	if !scientific {
		return true
	}
	if exponent != "" && (exponent[0] == '+' || exponent[0] == '-') {
		exponent = exponent[1:]
	}

	return exponent != "" && digits(exponent)
}

func digits(part string) bool {
	for i := range len(part) {
		if part[i] < '0' || part[i] > '9' {
			return false
		}
	}

	return true
}
