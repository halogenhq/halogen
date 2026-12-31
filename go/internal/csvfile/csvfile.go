// Package csvfile writes the lines of a CSV file that a spreadsheet opens, for
// an export and for the rows that an import refuses.
package csvfile

import (
	"bytes"
	"encoding/csv"
	"slices"
	"strings"
)

// BOM starts a CSV file, so that a spreadsheet reads it as UTF-8.
const BOM = "\ufeff"

// Line returns cells as a line of a CSV file, ended by CRLF, each cell that
// protected says so kept from running as a formula.
func Line(cells []string, protected []bool) string {
	return string(NewWriter().Line(slices.Clone(cells), protected))
}

// Writer writes the lines of a file. It ends a line with CRLF itself, since
// csv.Writer's UseCRLF also rewrites the line breaks inside the cells.
type Writer struct {
	buffer bytes.Buffer
	csv    *csv.Writer
}

// NewWriter returns a writer that has written no line.
func NewWriter() *Writer {
	l := &Writer{}
	l.csv = csv.NewWriter(&l.buffer)

	return l
}

// Line returns cells as [Line] does, until the next call, which overwrites
// it.
func (l *Writer) Line(cells []string, protected []bool) []byte {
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
// as a formula, or when it has such a quote already.
// conformance/vectors/csv-cells.json has the cases.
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
		if !isProtected(cell) {
			return cell
		}
	}

	return "'" + cell
}

// Unprotect returns the cell that [Protect] wrote as cell.
func Unprotect(cell string) string {
	if isProtected(cell) {
		return cell[1:]
	}

	return cell
}

func isProtected(cell string) bool {
	text := strings.TrimLeft(cell, "'")

	return text != "" && len(text) < len(cell) && strings.ContainsRune("=+-@\t\r\n", rune(text[0]))
}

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
