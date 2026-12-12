package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/table"
)

func TestAnEditableManagerColumnNeedsAWritableFormField(t *testing.T) {
	manager := halogen.NewRelationManager[user](func(s *shelf) *[]book { return &s.Books }).
		Table(func(b *book) *table.Table { return table.New(table.NewTextInputColumn(&b.Title)) })
	message := boot(t, halogen.NewPanel("admin", everyone()).Resources(shelves(manager), books()))
	if !strings.Contains(message, "books relation manager") || !strings.Contains(message, "title column writes through the form") {
		t.Errorf("missing explanation of the manager's unwritable field: %s", message)
	}
}
