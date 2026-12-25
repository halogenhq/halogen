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

// NameTabsAndLensesApart gives the screens of 0.7 a tab or a lens in place of
// their read.
var NameTabsAndLensesApart = db.Migration{
	Name: "2026_12_26_090000_name_tabs_and_lenses_apart",
	Run: func(ctx context.Context) error {
		if err := nameApartIn(ctx, "halogen_screens", "screen"); err != nil {
			return err
		}
		return nameApartIn(ctx, "halogen_conversation_messages", "steps")
	},
}

func nameApartIn(ctx context.Context, table, column string) error {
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
			value, err := nameApart(row.Value.Value)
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

func nameApart(value jsontext.Value) (jsontext.Value, error) {
	switch value.Kind() {
	case '[':
		var items []jsontext.Value
		if err := json.Unmarshal(value, &items); err != nil {
			return nil, err
		}
		for i, item := range items {
			var err error
			if items[i], err = nameApart(item); err != nil {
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
			if object[name], err = nameApart(member); err != nil {
				return nil, err
			}
		}
		read, isRead := object["read"]
		if _, ok := object["resource"]; ok && isRead && read.Kind() == '"' {
			var name string
			if err := json.Unmarshal(read, &name); err != nil {
				return nil, err
			}
			delete(object, "read")
			if slices.Contains(lenses, name) {
				object["lens"] = read
			} else {
				object["tab"] = read
			}
		}
		return json.Marshal(object)
	default:
		return value, nil
	}
}

//#endregion upgrade/0-8/tab-or-lens
