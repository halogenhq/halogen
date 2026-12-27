package migrations

//#region upgrade/0-8/tab-or-lens-undo
import (
	"context"
	"encoding/json/jsontext"
)

func nameTabsAndLensesTogether(ctx context.Context) error {
	return renameInScreens(ctx, nameTogether)
}

func nameTogether(object map[string]jsontext.Value) error {
	for _, member := range []string{"tab", "lens"} {
		name, ok := object[member]
		delete(object, member)
		if ok && name.Kind() == '"' {
			object["read"] = name
		}
	}
	return nil
}

//#endregion upgrade/0-8/tab-or-lens-undo
