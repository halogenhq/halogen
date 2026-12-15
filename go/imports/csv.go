package imports

import (
	"bytes"
	"encoding/csv"
	"errors"
	"io"
	"slices"
	"strings"
	"unicode"
	"unicode/utf8"

	"golang.org/x/text/encoding"
	"golang.org/x/text/encoding/charmap"
	utf16 "golang.org/x/text/encoding/unicode"

	"halogenhq.dev/halogen/internal/bind"
)

// separators are the separators that a file's cells may have, in the order
// that breaks a tie.
var separators = []rune{',', ';', '\t', '|'}

// readCSV returns the rows of a CSV file without its blank rows: in UTF-8,
// or UTF-16 after its byte order mark, or Windows-1252 when it isn't UTF-8;
// its cells separated by the separator that its header, past headerOffset
// rows, holds the most of.
func readCSV(data []byte, headerOffset int, limits caps) ([][]string, error) {
	text, err := decode(data)
	if err != nil {
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	}
	separator := separatorOf(text, headerOffset)
	// csv.Reader builds every cell of a row before a cap can refuse the row,
	// at some 40 bytes each, so no line may hold more separators than the
	// row's own and a full cell's.
	for line := range strings.Lines(text) {
		if strings.Count(line, string(separator)) > limits.columns+limits.cellBytes {
			return nil, &bind.ImportRefusal{Reason: "too_many_columns"}
		}
	}
	rows, err := parse(text, separator, limits, false)
	if errors.Is(err, csv.ErrBareQuote) {
		// A quote within a cell, as in 5" pipe, is text. Lazy quotes also take
		// a file cut inside a quoted cell, so no other file reads with them.
		rows, err = parse(text, separator, limits, true)
	}
	if _, malformed := errors.AsType[*csv.ParseError](err); malformed {
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	}

	return rows, err
}

// parse returns the rows of text without its blank rows, or the refusal of
// the first of limits that it reaches.
func parse(text string, separator rune, limits caps, lazyQuotes bool) ([][]string, error) {
	reader := csv.NewReader(strings.NewReader(text))
	reader.Comma, reader.LazyQuotes = separator, lazyQuotes
	reader.FieldsPerRecord = -1
	var rows [][]string
	for {
		row, err := reader.Read()
		if errors.Is(err, io.EOF) {
			return rows, nil
		}
		if err != nil {
			return nil, err
		}
		switch {
		case len(row) > limits.columns:
			return nil, &bind.ImportRefusal{Reason: "too_many_columns"}
		case slices.ContainsFunc(row, func(cell string) bool { return len(cell) > limits.cellBytes }):
			return nil, &bind.ImportRefusal{Reason: "cell_too_long", Row: len(rows) + 1}
		case strings.TrimSpace(strings.Join(row, "")) == "":
			continue
		case len(rows) >= limits.rows:
			return nil, &bind.ImportRefusal{Reason: "too_many_rows"}
		}
		rows = append(rows, row)
	}
}

// decode returns data as text: after a byte order mark in its encoding, as
// UTF-8 when it is, and else as Windows-1252.
func decode(data []byte) (string, error) {
	var decoder *encoding.Decoder
	switch {
	case bytes.HasPrefix(data, []byte{0xEF, 0xBB, 0xBF}):
		return strings.ToValidUTF8(string(data[3:]), string(utf8.RuneError)), nil
	case bytes.HasPrefix(data, []byte{0xFF, 0xFE}):
		decoder = utf16.UTF16(utf16.LittleEndian, utf16.ExpectBOM).NewDecoder()
	case bytes.HasPrefix(data, []byte{0xFE, 0xFF}):
		decoder = utf16.UTF16(utf16.BigEndian, utf16.ExpectBOM).NewDecoder()
	case utf8.Valid(data):
		return string(data), nil
	default:
		decoder = charmap.Windows1252.NewDecoder()
	}
	decoded, err := decoder.Bytes(data)

	return string(decoded), err
}

// separatorOf returns the separator that the header, the line past
// headerOffset lines that aren't blank, holds the most of outside quotes,
// or a comma when it holds none.
func separatorOf(text string, headerOffset int) rune {
	counts := make([]int, len(separators))
	line, blank, quoted := 0, true, false
scan:
	for _, char := range text {
		switch {
		case char == '"':
			quoted, blank = !quoted, false
		case (char == '\n' || char == '\r') && !quoted:
			if !blank {
				if line == headerOffset {
					break scan
				}
				line++
			}
			blank = true
		case !quoted:
			blank = blank && unicode.IsSpace(char)
			if line == headerOffset {
				for i, separator := range separators {
					if separator == char {
						counts[i]++
					}
				}
			}
		}
	}
	best := 0
	for i, count := range counts {
		if count > counts[best] {
			best = i
		}
	}
	if counts[best] == 0 {
		return ','
	}

	return separators[best]
}
