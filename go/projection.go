package halogen

import (
	"maps"
	"slices"

	"halogenhq.dev/halogen/schema"
)

// WithoutProjection sends the resource's pages whole records: every column
// of each row of the list and of the record of an edit or View page,
// columns that the user may not see included, rather than the route key,
// the record title attribute and the columns that the page shows. It suits
// a custom component that reads more of the record than the page declares,
// and halogen:doctor reports it.
func (r *Resource[M, U]) WithoutProjection() *Resource[M, U] {
	r.wholeRecords = true

	return r
}

// whole returns attributes, record's on its edit or View page, with each of
// record's other columns for a resource WithoutProjection.
func (r *Resource[M, U]) whole(record *M, attributes schema.ResourceRecord) (schema.ResourceRecord, error) {
	if !r.wholeRecords {
		return attributes, nil
	}
	all, err := wireRecord(record)
	if err != nil {
		return nil, err
	}
	for column, value := range all {
		if _, ok := attributes[column]; !ok {
			attributes[column] = value
		}
	}

	return attributes, nil
}

// rowColumns returns the columns of record that its row of the list holds:
// columns, or every one for a resource WithoutProjection.
func (r *Resource[M, U]) rowColumns(record schema.ResourceRecord, columns []string) []string {
	if r.wholeRecords {
		return slices.Sorted(maps.Keys(record))
	}

	return columns
}
