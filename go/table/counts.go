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

// countProblem returns what the count limit asks of a table that counts no
// records, which pages without a total.
func (t *Table) countProblem() error {
	var paging string
	switch t.pages {
	case pagingSimple:
		paging = "SimplePaginate()"
	case pagingCursor:
		paging = "CursorPaginate()"
	default:
		return nil
	}

	return fmt.Errorf("the table counts no records, which %s pages without: remove CountLimit(%d) or %s", paging, t.countLimit, paging)
}
