package halogen

import (
	"context"
	"encoding/json/v2"
	"maps"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// WithoutProjection sends the resource's pages whole records: every column
// of each row of the list and of the record of an edit or View page,
// columns that the user may not see included, rather than the route key,
// the record title attribute and the columns that the page shows. It suits
// a custom component that reads more of the record than the page declares,
// and halogen:doctor reports it. The HTTP API and the MCP server send whole
// rows of it too, without what their access keeps out.
func (r *Resource[M, U]) WithoutProjection() *Resource[M, U] {
	r.engine.wholeRecords = true

	return r
}

func (r *resource) whole(record any, attributes schema.ResourceRecord) (schema.ResourceRecord, error) {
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
	list    *bind.Table
	columns []string
	whole   bool
	// title adds the record's title to its row.
	title func(ctx context.Context, row schema.ResourceRecord, record any) error
	// joined holds the join-row columns of each record of a relation
	// manager's page, in the order of the records.
	joined []schema.ResourceRecord
}

// write fills paginator's rows, in the order of records, pointers to the model's structs.
func (w rowWriter) write(ctx context.Context, paginator json.Marshaler, records []any) (schema.Records, error) {
	page, rows, err := bind.PageRecords(paginator)
	if err != nil {
		return schema.Records{}, err
	}
	writer := wire.NewWriter()
	for i := range rows {
		var joined schema.ResourceRecord
		if w.joined != nil {
			joined = w.joined[i]
		}
		if rows[i], err = w.row(ctx, writer, records[i], joined); err != nil {
			return schema.Records{}, err
		}
	}

	return page, nil
}

// A join row's columns go in before the list renders the row, as its own do.
func (w rowWriter) row(ctx context.Context, writer *wire.Writer, record any, joined schema.ResourceRecord) (schema.ResourceRecord, error) {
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
	maps.Copy(row, joined)
	if err := w.list.Row(ctx, writer, record, row); err != nil {
		return nil, err
	}

	return row, w.title(ctx, row, record)
}
