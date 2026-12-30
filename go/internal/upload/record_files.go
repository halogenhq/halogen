package upload

import (
	"context"
	"encoding/json/jsontext"
	"strings"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// RecordFile is a file that a save of a form stored, which a record holds.
type RecordFile struct {
	File
	Directory string
	// Name is the random part of the path, which names the file alone, or the
	// path of a file that no save stored.
	Name string
	// Field is the column that holds the file, itself or in its items.
	Field string
	// Stays is whether the file outlives the record.
	Stays bool
}

// RecordFiles returns the files that a save of inputs stored, which
// attributes holds in its file fields, in the items of its lists and as the
// attachments of its content.
func RecordFiles(ctx context.Context, inputs []bind.Input, attributes schema.ResourceRecord) ([]RecordFile, error) {
	held, err := recordFiles(ctx, inputs, attributes, Viewer{})
	if err != nil {
		return nil, err
	}
	var stored []RecordFile
	for field, files := range held {
		field, _, _ = strings.Cut(field, ".")
		for _, path := range files.paths {
			if name, ok := files.upload.StoredName(path); ok {
				stored = append(stored, RecordFile{
					File: File{Storage: files.upload.Storage, Path: path}, Directory: files.upload.Directory, Name: name, Field: field, Stays: files.upload.KeptWithoutRecord,
				})
			}
		}
	}

	return stored, nil
}

// Naming returns what of value, a column's JSON, names one of files: a path,
// the items of a list that hold one, or the text that mentions one, whose
// path stands for it. It returns nil when value names none.
func Naming(value jsontext.Value, files []RecordFile) any {
	return naming(decoded(value), files)
}

func naming(value any, files []RecordFile) any {
	switch value := value.(type) {
	case string:
		for _, file := range files {
			if strings.Contains(value, file.Name) {
				return file.Path
			}
		}
	case []any:
		var named []any
		for _, item := range value {
			if item := naming(item, files); item != nil {
				named = append(named, item)
			}
		}
		if len(named) > 0 {
			return named
		}
	case map[string]any:
		named := map[string]any{}
		for name, item := range value {
			if item := naming(item, files); item != nil {
				named[name] = item
			}
		}
		if len(named) == 0 {
			return nil
		}
		if kind, ok := value["type"].(string); ok {
			named["type"] = kind
		}
		return named
	}

	return nil
}
