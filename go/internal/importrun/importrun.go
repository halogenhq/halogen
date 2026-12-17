// Package importrun holds the labels of a panel's import's workflow run, by
// which "Try again" finds a failed run, checks that it is the user's and
// follows it again, by which an import finds another one of the user's into
// the same list, and by which a plugin tells an import's run from the
// application's own.
package importrun

const (
	// Import labels the run with the import's ID.
	Import = "import"
	// Rows labels it with how many rows the file holds.
	Rows = "rows"
	// List labels it with the list that it imports into, for the user.
	List = "list"
)

// Is reports whether a run's labels are an import's.
func Is(attributes map[string]string) bool {
	for _, label := range []string{Import, Rows, List} {
		if _, ok := attributes[label]; !ok {
			return false
		}
	}

	return true
}
