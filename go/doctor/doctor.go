// Package doctor holds what halogen:doctor and a panel's readiness route
// report: each resource checked against its model's table as the database
// has it, with the policy function that decides each of its abilities, and
// the panel's defaults that are unsafe outside local development.
//
// The comparison is driver-free: it reads only the presence of the columns,
// their nullability and the indexes, through Laravel for Go's schema
// inspection, since every engine names its types its own way.
package doctor

import (
	"context"
	"fmt"
	"slices"
	"strings"

	"go.laravel.com/db"
)

// LargeTable is how many rows a table holds before its list should page
// without counting them, and its searches need an index of their own.
const LargeTable = 100_000

// Report is what halogen:doctor found of a panel: its own problems, its
// plugins and themes, and each resource's problems.
type Report struct {
	Findings  []string   `json:"findings"`
	Plugins   []Plugin   `json:"plugins"`
	Themes    []Theme    `json:"themes"`
	Resources []Resource `json:"resources"`
}

// PanelReport is the report of the panel whose ID is ID.
type PanelReport struct {
	ID string `json:"id"`
	Report
}

// Reports are the reports of an application's panels, as halogen:doctor
// --json prints them.
type Reports struct {
	Panels []PanelReport `json:"panels"`
	// Problems is how many problems the panels' reports hold together.
	Problems int `json:"problems"`
}

// Add adds the report of the panel whose ID is id.
func (r *Reports) Add(id string, report Report) {
	r.Panels = append(r.Panels, PanelReport{ID: id, Report: report})
	r.Problems += report.Count()
}

// Plugin is one of the panel's plugins, which a plugin's issue template asks
// for first.
type Plugin struct {
	// ID is the plugin's ID, such as redirects.
	ID string `json:"id"`
	// Name is its type, such as redirects.Plugin[models.User].
	Name string `json:"name"`
	// Version is the version of its module that the application was built
	// with, (devel) for the application's own module or one that a replace
	// directive points at a directory, or nil when the binary records none.
	Version *string `json:"version"`
	// Schema is the schema version that its bundle was built for.
	Schema int `json:"schema"`
	// AssetModules are its asset modules.
	AssetModules []AssetModule `json:"assetModules"`
	// Settings is checked for a plugin whose CheckSettings checks the
	// deployment's settings at boot, and none for one without settings.
	Settings string `json:"settings"`
	// Advisories are the plugin directory's advisories that name its
	// version, with halogen:doctor --advisories, and nil without it.
	Advisories []Advisory `json:"advisories,omitzero"`
}

// Advisory is one of the plugin directory's advisories that names the
// version of an installed plugin.
type Advisory struct {
	// ID is its ID in the directory, such as HALOGEN-2026-0001.
	ID string `json:"id"`
	// Severity is low, medium, high or critical.
	Severity string `json:"severity"`
	// Summary says what it lets someone do, in one sentence.
	Summary string `json:"summary"`
	// URL is the page that describes it.
	URL string `json:"url"`
	// Fixed is the first version that fixes it, or nil when none does.
	Fixed *string `json:"fixed"`
}

// AssetModule is one of a plugin's asset modules, and the renderer whose
// panels load it.
type AssetModule struct {
	// Module is its URL, or its namespace and path, such as
	// redirects/redirects.js.
	Module string `json:"module"`
	// Renderer is the ID of the renderer that it is written for, or nil for
	// custom elements, which every renderer hosts.
	Renderer *string `json:"renderer"`
}

// Theme is one of the panel's theme presets.
type Theme struct {
	// ID is the theme's ID, such as soft-theme.
	ID string `json:"id"`
	// Contract is the version of the theme contract that it targets.
	Contract int `json:"contract"`
}

// Count returns how many problems the report holds, the panel's, its
// plugins' advisories and its resources' together.
func (r Report) Count() int {
	count := len(r.Findings)
	for _, plugin := range r.Plugins {
		count += len(plugin.Advisories)
	}
	for _, resource := range r.Resources {
		count += len(resource.Findings)
	}

	return count
}

// Resource is what halogen:doctor found of a resource.
type Resource struct {
	Slug     string   `json:"slug"`
	Policy   []Policy `json:"policy"`
	Findings []string `json:"findings"`
}

// Policy is the policy's function that decides one of a resource's
// abilities, such as view_any and policies.ViewAnyPosts.
type Policy struct {
	Ability string `json:"ability"`
	Method  string `json:"method"`
}

// Inspection is what halogen:doctor reads of a resource: how the resource
// reads its model's table, and the table as the database has it.
type Inspection struct {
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
	// Sorted are the model's columns that the list sorts by.
	Sorted []string
	// Searched are the model's columns that the list searches.
	Searched []string
	// OrderIndex is the index that the order the list opens in lacks, such as
	// "stage, published_at desc, id desc", or "" when the table has one or
	// none can hold it.
	OrderIndex string
	// Counted is whether each page of the list counts the records.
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
	// Rows is how many rows the table holds.
	Rows int64
}

// Read reads table's columns, indexes, foreign keys and rows into i from
// the database on ctx.
func (i *Inspection) Read(ctx context.Context, table string) error {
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
	if i.ForeignKeys, err = schema.ForeignKeys(ctx, table); err != nil {
		return err
	}
	rows, err := db.Table(table).Count(ctx)
	i.Rows = int64(rows)

	return err
}

// Findings returns the problems of the resource that i inspects.
func (i Inspection) Findings() []string {
	name := i.Table
	if len(i.Columns) == 0 {
		return []string{fmt.Sprintf("The table `%s` doesn't exist: run its migration.", name)}
	}
	var findings []string
	for _, column := range i.ModelColumns {
		if _, ok := i.column(column); !ok {
			findings = append(findings, fmt.Sprintf("`%s.%s` is missing, which the model reads.", name, column))
		}
	}
	for _, column := range i.Written {
		stored, ok := i.column(column)
		switch {
		case !ok:
		// A NOT NULL column with a default takes it for a nil pointer that
		// the field's db:",default" leaves out.
		case slices.Contains(i.Pointers, column) && !stored.Nullable && stored.Default == nil:
			findings = append(findings, fmt.Sprintf("`%s.%s` is `NOT NULL` with no default, but the model's field is a pointer, so a save without a value fails.", name, column))
		case !slices.Contains(i.Pointers, column) && !slices.Contains(i.Scanners, column) && stored.Nullable:
			findings = append(findings, fmt.Sprintf("`%s.%s` allows `NULL`, but the model's field isn't a pointer, so a record with none fails to load.", name, column))
		}
	}
	for _, column := range i.Unique {
		if i.hasUniqueIndex(column) {
			continue
		}
		if i.TenantKey != "" {
			findings = append(findings, fmt.Sprintf("`%s.%s` is unique with no unique index on it alone or on `(%s, %s)`, so two saves at once can both pass the check.", name, column, i.TenantKey, column))
		} else {
			findings = append(findings, fmt.Sprintf("`%s.%s` is unique with no unique index on it alone, so two saves at once can both pass the check.", name, column))
		}
	}
	var keys [][]string
	for _, key := range i.ForeignKeys {
		keys = append(keys, key.Columns)
	}
	for _, key := range i.RelationKeys {
		if !slices.ContainsFunc(keys, func(columns []string) bool { return slices.Equal(columns, []string{key}) }) {
			keys = append(keys, []string{key})
		}
	}
	for _, key := range keys {
		if !i.leadsAnIndex(key) {
			findings = append(findings, fmt.Sprintf("`%s.%s` is a relation's key with no index, which its relation managers, filters, counts and cascades look up.", name, strings.Join(key, ", ")))
		}
	}
	for _, column := range i.Sorted {
		if i.sortsByAnIndex(column) {
			continue
		}
		if i.TenantKey != "" {
			findings = append(findings, fmt.Sprintf("`%s.%s` sorts the list with no index on it after `%s`, so each sort reads the whole table.", name, column, i.TenantKey))
		} else {
			findings = append(findings, fmt.Sprintf("`%s.%s` sorts the list with no index, so each sort reads the whole table.", name, column))
		}
	}
	// A search for a part of a value reads every row whatever the column's
	// B-tree index, which matters only once the table is large.
	if i.Rows >= LargeTable {
		// An order that an index holds in part still sorts the rows that tie on what it holds.
		if i.OrderIndex != "" {
			findings = append(findings, fmt.Sprintf("`%s` holds %d rows with no index in the list's default order, so each page sorts the rows it matches: index `(%s)`.", name, i.Rows, i.OrderIndex))
		}
		for _, column := range i.Searched {
			findings = append(findings, fmt.Sprintf("`%s.%s` is searched in %d rows, each of which a search reads: give it a trigram or full-text index.", name, column, i.Rows))
		}
		if i.Counted {
			findings = append(findings, fmt.Sprintf("`%s` holds %d rows, which each page of the list counts: SimplePaginate or CursorPaginate skip the count.", name, i.Rows))
		}
	}
	if i.WholeRecords {
		findings = append(findings, "WithoutProjection sends the pages whole records, every column a user may not see included.")
	}

	return findings
}

func (i Inspection) column(name string) (db.ColumnInfo, bool) {
	at := slices.IndexFunc(i.Columns, func(column db.ColumnInfo) bool { return column.Name == name })
	if at < 0 {
		return db.ColumnInfo{}, false
	}

	return i.Columns[at], true
}

func (i Inspection) leadsAnIndex(columns []string) bool {
	return slices.ContainsFunc(i.Indexes, func(index db.IndexInfo) bool {
		return len(index.Columns) >= len(columns) && slices.Equal(index.Columns[:len(columns)], columns)
	})
}

// The tenant's column leads the index of a tenant-owned resource.
func (i Inspection) sortsByAnIndex(column string) bool {
	lead := []string{column}
	if i.TenantKey != "" {
		lead = []string{i.TenantKey, column}
	}

	return i.leadsAnIndex(lead)
}

// A tenant-owned resource's check adds the tenant's column.
func (i Inspection) hasUniqueIndex(column string) bool {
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
