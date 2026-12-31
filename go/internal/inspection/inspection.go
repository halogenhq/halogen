// Package inspection checks a resource against its model's table as the
// database has it, for halogen:doctor and a panel's checkup.
//
// The comparison is driver-free: it reads only the presence of the columns,
// their nullability, the limits of their texts and the indexes, through
// Laravel Go's schema inspection, since every engine names its types its own
// way.
package inspection

import (
	"context"
	"fmt"
	"regexp"
	"slices"
	"strings"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/doctor"
)

// large is how many rows a table holds before a page that counts, sorts,
// looks up or searches them all is slow.
const large = 100_000

// The type of a text column with a limit, as each engine names it.
var textLimit = regexp.MustCompile(`char[a-z ]*\((\d+)\)`)

// Resource is what halogen:doctor reads of a resource: how the resource
// reads its model's table, and the table as the database has it.
type Resource struct {
	// Table is the model's table.
	Table string
	// ModelColumns are the model's columns.
	ModelColumns []string
	// Pointers are the model's columns whose fields are pointers, which
	// hold NULL.
	Pointers []string
	// Scanners are the model's columns whose fields scan the database's
	// value themselves, which may read NULL.
	Scanners []string
	// RelationKeys are the model's columns that hold the key of a
	// belongs-to relationship.
	RelationKeys []string
	// MorphKeys are the type's and the key's columns of each morph_to
	// relationship of the model, which a lookup reads together.
	MorphKeys [][]string
	// Written are the model's columns that the resource's form writes,
	// whose fields must agree with the columns' nullability.
	Written []string
	// TenantKey is a tenant-owned resource's column that holds the record's
	// tenant, which every query of its list and every check of its unique
	// fields filters by, so an index serves its sorts after that column and
	// a unique index on the column with it enforces each unique field.
	TenantKey string
	// Unique are the form's columns that no other record may hold.
	Unique []string
	// AnyLength are the form's columns whose fields limit no text's length.
	AnyLength []string
	// Sorted are the model's columns that the list sorts by.
	Sorted []string
	// Searched are the model's columns that a search of the list reads in
	// every row, and none for a search mode that reads an index.
	Searched []string
	// OrderIndex is the index that the order the list opens in lacks, such as
	// "stage, published_at desc, id desc", or "" when the table has one or
	// none can hold it.
	OrderIndex string
	// Counted is whether each page of the list counts every record.
	Counted bool
	// WholeRecords is whether the pages receive every column of a record,
	// rather than those that the resource shows (WithoutProjection).
	WholeRecords bool
	// Columns are the table's columns, none when the table doesn't exist.
	Columns []db.ColumnInfo
	// Indexes are the table's indexes, with its primary key.
	Indexes []db.IndexInfo
	// ForeignKeys are the table's foreign keys.
	ForeignKeys []db.ForeignKeyInfo
}

// Read reads table's columns, indexes and foreign keys into i from the
// database on ctx.
func (i *Resource) Read(ctx context.Context, table string) error {
	i.Table = table
	schema := db.From(ctx).Schema()
	exists, err := schema.HasTable(ctx, table)
	if err != nil || !exists {
		return err
	}
	if i.Columns, err = schema.Columns(ctx, table); err != nil {
		return err
	}
	if i.Indexes, err = schema.Indexes(ctx, table); err != nil {
		return err
	}
	i.ForeignKeys, err = schema.ForeignKeys(ctx, table)

	return err
}

// Growth returns what the table's many rows make slow, which is advice, and
// no problem. It counts no more rows than tell a large table.
func (i Resource) Growth(ctx context.Context) ([]string, error) {
	advice := i.advice()
	if len(i.Columns) == 0 || len(advice) == 0 {
		return nil, nil
	}
	rows, err := db.Table(i.Table).Limit(large).Count(ctx)
	if err != nil || rows < large {
		return nil, err
	}

	return advice, nil
}

func (i Resource) advice() []string {
	var advice []string
	var keys [][]string
	for _, key := range i.ForeignKeys {
		keys = append(keys, key.Columns)
	}
	for _, key := range i.RelationKeys {
		if !slices.ContainsFunc(keys, func(columns []string) bool { return slices.Equal(columns, []string{key}) }) {
			keys = append(keys, []string{key})
		}
	}
	keys = append(keys, i.MorphKeys...)
	for _, key := range keys {
		if !i.isLookedUpBy(key) {
			advice = append(advice, fmt.Sprintf("`%s.%s` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.", i.Table, strings.Join(key, ", ")))
		}
	}
	for _, column := range i.Sorted {
		if i.sortsByAnIndex(column) {
			continue
		}
		if i.TenantKey != "" {
			advice = append(advice, fmt.Sprintf("`%s.%s` sorts the list with no index on it after `%s`, so each sort reads the whole table.", i.Table, column, i.TenantKey))
		} else {
			advice = append(advice, fmt.Sprintf("`%s.%s` sorts the list with no index, so each sort reads the whole table.", i.Table, column))
		}
	}
	// An order that an index holds in part still sorts the rows that tie on what it holds.
	if i.OrderIndex != "" {
		advice = append(advice, fmt.Sprintf("`%s` holds 100,000 rows or more with no index in the list's default order, so each page sorts the rows it matches: index `(%s)`.", i.Table, i.OrderIndex))
	}
	// A search for a part of a value reads every row whatever the column's B-tree index.
	for _, column := range i.Searched {
		advice = append(advice, fmt.Sprintf("`%s.%s` is searched in 100,000 rows or more, each of which a search reads: choose a SearchMode that reads an index.", i.Table, column))
	}
	if i.Counted {
		advice = append(advice, fmt.Sprintf("`%s` holds 100,000 rows or more, which each page of the list counts: CountLimit bounds the count, and SimplePaginate and CursorPaginate skip it.", i.Table))
	}

	return advice
}

// Findings returns the problems of the resource that i inspects.
func (i Resource) Findings() []doctor.Finding {
	name := i.Table
	if len(i.Columns) == 0 {
		return []doctor.Finding{doctor.Blocker(fmt.Sprintf("The table `%s` doesn't exist: run its migration.", name))}
	}
	var findings []doctor.Finding
	for _, column := range i.ModelColumns {
		if _, ok := i.column(column); !ok {
			findings = append(findings, doctor.Blocker(fmt.Sprintf("`%s.%s` is missing, which the model reads.", name, column)))
		}
	}
	for _, column := range i.Written {
		stored, ok := i.column(column)
		switch {
		case !ok:
		// A NOT NULL column with a default takes it for a nil pointer that
		// the field's db:",default" leaves out.
		case slices.Contains(i.Pointers, column) && !stored.Nullable && stored.Default == nil:
			findings = append(findings, doctor.Advice(fmt.Sprintf("`%s.%s` is `NOT NULL` with no default, but the model's field is a pointer, so a save without a value fails.", name, column)))
		case !slices.Contains(i.Pointers, column) && !slices.Contains(i.Scanners, column) && stored.Nullable:
			findings = append(findings, doctor.Advice(fmt.Sprintf("`%s.%s` allows `NULL`, but the model's field isn't a pointer, so a record with none fails to load.", name, column)))
		}
	}
	for _, column := range i.AnyLength {
		if stored, _ := i.column(column); textLimit.MatchString(stored.Type) {
			findings = append(findings, doctor.Advice(fmt.Sprintf("`%s.%s` holds %s characters, but its field has no MaxLength, so a save with a longer text fails.", name, column, textLimit.FindStringSubmatch(stored.Type)[1])))
		}
	}
	for _, column := range i.Unique {
		if i.hasUniqueIndex(column) {
			continue
		}
		if i.TenantKey != "" {
			findings = append(findings, doctor.Advice(fmt.Sprintf("`%s.%s` is unique with no unique index on it alone or on `(%s, %s)`, so two saves at once can both pass the check.", name, column, i.TenantKey, column)))
		} else {
			findings = append(findings, doctor.Advice(fmt.Sprintf("`%s.%s` is unique with no unique index on it alone, so two saves at once can both pass the check.", name, column)))
		}
	}
	if i.WholeRecords {
		findings = append(findings, doctor.Advice("WithoutProjection sends the pages whole records, every column a user may not see included."))
	}

	return findings
}

func (i Resource) column(name string) (db.ColumnInfo, bool) {
	at := slices.IndexFunc(i.Columns, func(column db.ColumnInfo) bool { return column.Name == name })
	if at < 0 {
		return db.ColumnInfo{}, false
	}

	return i.Columns[at], true
}

func (i Resource) leadsAnIndex(columns []string) bool {
	return slices.ContainsFunc(i.Indexes, func(index db.IndexInfo) bool {
		return len(index.Columns) >= len(columns) && slices.Equal(index.Columns[:len(columns)], columns)
	})
}

// An index that starts with the columns of key, in any order, serves a lookup
// by them.
func (i Resource) isLookedUpBy(key []string) bool {
	return slices.ContainsFunc(i.Indexes, func(index db.IndexInfo) bool {
		return len(index.Columns) >= len(key) &&
			!slices.ContainsFunc(key, func(column string) bool { return !slices.Contains(index.Columns[:len(key)], column) })
	})
}

// The tenant's column leads the index of a tenant-owned resource.
func (i Resource) sortsByAnIndex(column string) bool {
	lead := []string{column}
	if i.TenantKey != "" {
		lead = []string{i.TenantKey, column}
	}

	return i.leadsAnIndex(lead)
}

// A tenant-owned resource's check adds the tenant's column.
func (i Resource) hasUniqueIndex(column string) bool {
	return slices.ContainsFunc(i.Indexes, func(index db.IndexInfo) bool {
		if !index.Unique && !index.Primary {
			return false
		}
		switch columns := index.Columns; {
		case len(columns) == 1:
			return columns[0] == column
		case len(columns) == 2 && i.TenantKey != "":
			return (columns[0] == i.TenantKey && columns[1] == column) || (columns[0] == column && columns[1] == i.TenantKey)
		}
		return false
	})
}
