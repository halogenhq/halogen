package export

import (
	"bufio"
	"io"
	"iter"
	"strings"

	"halogenhq.dev/halogen/internal/bind"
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
func (CSV) Write(w io.Writer, headers []string, protected []bool, rows iter.Seq2[[]bind.ExportCell, error]) error {
	buffered := bufio.NewWriterSize(w, 64<<10)
	if _, err := buffered.WriteString(BOM + Line(headers, protected)); err != nil {
		return err
	}
	for cells, err := range rows {
		if err != nil {
			return err
		}
		texts := make([]string, len(cells))
		for i, cell := range cells {
			texts[i] = cell.Text
		}
		if _, err := buffered.WriteString(Line(texts, protected)); err != nil {
			return err
		}
	}

	return buffered.Flush()
}

// Line returns cells as a line of a CSV file, ended by CRLF: each cell that
// protected says so kept from running as a formula, and quoted when it
// holds a comma, a quote or a line break.
func Line(cells []string, protected []bool) string {
	var line strings.Builder
	for i, cell := range cells {
		if i > 0 {
			line.WriteByte(',')
		}
		if i < len(protected) && protected[i] {
			cell = Protect(cell)
		}
		if !strings.ContainsAny(cell, ",\"\r\n") {
			line.WriteString(cell)
			continue
		}
		line.WriteString(`"` + strings.ReplaceAll(cell, `"`, `""`) + `"`)
	}
	line.WriteString("\r\n")

	return line.String()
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
