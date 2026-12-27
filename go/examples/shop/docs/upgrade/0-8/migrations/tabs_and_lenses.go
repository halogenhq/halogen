package migrations

//#region upgrade/0-8/tab-or-lens
import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"

	"go.laravel.com/crypt"
	"go.laravel.com/db"
)

// lenses holds the names of your lenses. Any other name is a tab's.
var lenses = []string{"low-stock"}

func nameTabsAndLensesApart(ctx context.Context) error {
	return renameInScreens(ctx, nameApart)
}

func nameApart(object map[string]jsontext.Value) error {
	read, ok := object["read"]
	if !ok || read.Kind() != '"' {
		return nil
	}
	var name string
	if err := json.Unmarshal(read, &name); err != nil {
		return err
	}
	delete(object, "read")
	if slices.Contains(lenses, name) {
		object["lens"] = read
	} else {
		object["tab"] = read
	}
	return nil
}

// renameInScreens calls rename with each object that names a resource.
func renameInScreens(ctx context.Context, rename func(map[string]jsontext.Value) error) error {
	if err := renameIn(ctx, "halogen_screens", "screen", rename); err != nil {
		return err
	}
	return renameIn(ctx, "halogen_conversation_messages", "steps", rename)
}

func renameIn(ctx context.Context, table, column string, rename func(map[string]jsontext.Value) error) error {
	type row struct {
		ID    string
		Value crypt.Encrypted[jsontext.Value]
	}
	query := db.Table(table).Select("id", column+" as value")
	for rows, err := range query.ChunkByID[row](ctx, 100, "id") {
		if err != nil {
			return err
		}
		for _, row := range rows {
			value, err := renamed(row.Value.Value, rename)
			if err != nil {
				return err
			}
			_, err = db.Table(table).WhereEq("id", row.ID).
				Update(ctx, db.Values{column: crypt.NewEncrypted(value)})
			if err != nil {
				return err
			}
		}
	}
	return nil
}

func renamed(value jsontext.Value, rename func(map[string]jsontext.Value) error) (jsontext.Value, error) {
	switch value.Kind() {
	case '[':
		var items []jsontext.Value
		if err := json.Unmarshal(value, &items); err != nil {
			return nil, err
		}
		for i, item := range items {
			var err error
			if items[i], err = renamed(item, rename); err != nil {
				return nil, err
			}
		}
		return json.Marshal(items)
	case '{':
		var object map[string]jsontext.Value
		if err := json.Unmarshal(value, &object); err != nil {
			return nil, err
		}
		for name, member := range object {
			var err error
			if object[name], err = renamed(member, rename); err != nil {
				return nil, err
			}
		}
		if _, ok := object["resource"]; ok {
			if err := rename(object); err != nil {
				return nil, err
			}
		}
		return json.Marshal(object)
	default:
		return value, nil
	}
}

//#endregion upgrade/0-8/tab-or-lens
