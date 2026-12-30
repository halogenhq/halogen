package table

import "fmt"

// CountLimit counts at most limit of the list's records, for a table too
// large to count whole on each visit: past it, the total reads as limit and
// more, and the list has no last page. A page past the limit still reads
// its records.
func (t *Table) CountLimit(limit int) *Table {
	if limit < 1 {
		t.problems = append(t.problems, fmt.Errorf("the table's CountLimit is %d: count at least one record", limit))
		return t
	}
	t.countLimit = limit

	return t
}
