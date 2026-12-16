package halogen

import (
	"encoding/json/v2"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/wire"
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

func (r *Resource[M, U]) whole(record *M, attributes schema.ResourceRecord) (schema.ResourceRecord, error) {
	if !r.wholeRecords {
		return attributes, nil
	}
	all, err := wire.Record(record)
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

// rowWriter writes a page of a list's records from the columns that the
// list shows, or from every column when whole is set.
type rowWriter struct {
	model   reflect.Type
	list    *bind.Table
	columns []string
	whole   bool
	// title adds the record's title to its row.
	title func(row schema.ResourceRecord, record any) error
}

// write fills paginator's rows, in the order of records, pointers to the model's structs.
func (w rowWriter) write(paginator json.Marshaler, records []any) (schema.Records, error) {
	page, rows, err := bind.PageRecords(paginator)
	if err != nil {
		return schema.Records{}, err
	}
	writer := wire.NewWriter(w.model)
	for i := range rows {
		if rows[i], err = w.row(writer, records[i]); err != nil {
			return schema.Records{}, err
		}
	}

	return page, nil
}

func (w rowWriter) row(writer *wire.Writer, record any) (schema.ResourceRecord, error) {
	var row schema.ResourceRecord
	var err error
	if w.whole {
		row, err = wire.Record(record)
	} else {
		row, err = writer.Attributes(record, w.columns)
	}
	if err != nil {
		return nil, err
	}
	if err := w.list.Row(writer, record, row); err != nil {
		return nil, err
	}

	return row, w.title(row, record)
}
