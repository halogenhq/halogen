package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
)

// A write is what a page, a program or a job has a resource save, whose kind decides what sets it apart from another.
type write struct {
	kind writeKind
	// The input by field, as JSON, so that a number keeps every digit.
	values map[string]jsontext.Value
	// The version that the writer read, or nothing to compare none.
	version string
	// The button beside the form's own save that sent it, or nil.
	button *bind.SaveButton
	// What a Precognition request asks to validate, or nil for a save.
	check *validate.Precognition
	// The session that uploaded the files whose tokens the values hold.
	session string
	// The built-in Edit's SaveFunc, in place of the resource's own save.
	replaced func(ctx context.Context, record any, values db.Values) error
	// The record that a replicate copies, whose plugins' values copy themselves to the new one through their Replicate,
	// but for the fields of excludedRelatedValues.
	source                any
	excludedRelatedValues []string
}

type writeKind int

const (
	// The whole form of a page or of a modal.
	writeForm writeKind = iota
	// A section of the edit page, which saves alone.
	writeSection
	// An editable cell of a list.
	writeCell
	// The HTTP API's or the MCP server's.
	writeProgram
	// The values that an undo puts back.
	writeUndo
	// A row of an import's file.
	writeImport
	// The values of the record that Replicate copies.
	writeReplica
)

// isPart reports whether an update writes the fields of its values alone, so that the record keeps the rest.
func (k writeKind) isPart() bool {
	return k != writeForm && k != writeReplica
}

// isFormless reports whether no form holds the values, so that nobody filled an extra input that a form requires, but for
// what an import's own fills send.
func (k writeKind) isFormless() bool {
	return k == writeImport || k == writeReplica
}

// traced is the action that the write's spans name, where a page's names action.
func (k writeKind) traced(action string) string {
	if k == writeImport {
		return "import"
	}

	return action
}

// sentWrite returns the write that the request of a page's form sends.
func sentWrite(r *web.Request, kind writeKind) (write, error) {
	values, err := validate.Values(r)
	if err != nil {
		return write{}, err
	}
	version, _, err := versionIn(values)
	if err != nil {
		return write{}, err
	}
	return write{kind: kind, values: values, version: version, check: precognitionOf(r), session: upload.SessionOf(r)}, nil
}

// sentForm returns the write that the request of the resource's form sends, with the button that sent it.
func (r *resource) sentForm(q *web.Request, kind writeKind) (write, error) {
	var button *bind.SaveButton
	if name := q.URL.Query().Get("_button"); name != "" {
		at := slices.IndexFunc(r.resolved.saveButtons, func(button bind.SaveButton) bool { return button.Schema.Name == name })
		if at < 0 {
			return write{}, web.Errorf(http.StatusNotFound, "Not Found")
		}
		button = &r.resolved.saveButtons[at]
	}
	sent, err := sentWrite(q, kind)
	sent.button = button

	return sent, err
}

// versionIn returns the version that a page sends beside its fields, as it showed it, and whether it sends one.
func versionIn(values map[string]jsontext.Value) (version string, sent bool, err error) {
	switch held := values["version"]; held.Kind() {
	case 0, 'n':
		return "", false, nil
	case '"':
		err := json.Unmarshal(held, &version)
		return version, true, err
	default:
		return string(held), true, nil
	}
}

// inputs returns fields as the write takes them: an import writes its columns even where the page locks their fields, as
// one that only an import sets.
func (w write) inputs(fields []bind.Input) []bind.Input {
	if w.kind != writeImport {
		return fields
	}
	fields = slices.Clone(fields)
	for i, field := range fields {
		if _, ok := w.values[field.Field.Column]; ok {
			fields[i].Unwritten = slices.Clone(field.HiddenOn)
		}
	}

	return fields
}
