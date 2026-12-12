package table

import (
	"fmt"

	"halogenhq.dev/halogen/schema"
)

// LazyLoaded loads the list's records after its page, which paints the
// table's frame and placeholders of its rows at once and asks for the
// records right after, for a table whose query stays slow after indexing.
// A relation manager's tab loads its records as it opens, so a manager's
// table can't.
func (t *Table) LazyLoaded() *Table {
	t.lazyLoaded = true

	return t
}

// Lazy computes a computed column's values once the list's table shows,
// for the rows of its page, rather than with the rows, as for a value that
// is slow to compute. The cell shows a placeholder until then. A relation
// manager's and a table widget's rows carry the value.
func (c *TextColumn) Lazy() *TextColumn {
	c.lazy = true

	return c
}

// lazyColumn makes text, a column over shown, load its values after the
// rows when the column is Lazy, which only a computed column can.
func (c *TextColumn) lazyColumn(text *schema.TextColumn, shown source) error {
	if !c.lazy {
		return nil
	}
	if shown.computed == nil {
		return fmt.Errorf("the %s column isn't computed, and only a computed column's values load after the rows: drop Lazy, or compute the column with NewComputedTextColumn", text.Name)
	}
	text.Lazy = new(true)
	shown.computed.Lazy = true

	return nil
}
