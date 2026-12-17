// Package admin holds the JSON Lines format and the products that offer it of the Go edition's page "Export records"
// (docs/go/resources/exports.md).
package admin

//#region resources/exports/4
import (
	"encoding/json/v2"
	"io"
	"iter"

	"halogenhq.dev/halogen/export"
)

// JSONLines is one JSON object a line, which the warehouse's stock system
// reads.
type JSONLines struct{}

// ID returns json-lines.
func (JSONLines) ID() string { return "json-lines" }

// Label returns the name that the dialog shows.
func (JSONLines) Label() string { return "JSON Lines" }

// Extension returns jsonl.
func (JSONLines) Extension() string { return "jsonl" }

// ContentType returns the media type of JSON Lines.
func (JSONLines) ContentType() string { return "application/jsonl" }

// IsStreamed reports true: each line is written as its record is read.
func (JSONLines) IsStreamed() bool { return true }

// Write writes an object of the cells by their column's header, a line each.
func (JSONLines) Write(w io.Writer, headers []string, _ []bool, rows iter.Seq2[[]export.Cell, error]) error {
	for cells, err := range rows {
		if err != nil {
			return err
		}
		line := make(map[string]string, len(headers))
		for i, cell := range cells {
			line[headers[i]] = cell.Text
		}
		if err := json.MarshalWrite(w, line, json.Deterministic(true)); err != nil {
			return err
		}
		if _, err := io.WriteString(w, "\n"); err != nil {
			return err
		}
	}

	return nil
}

//#endregion resources/exports/4
