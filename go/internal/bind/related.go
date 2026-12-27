package bind

import (
	"errors"
	"fmt"
	"reflect"
	"runtime"
	"strings"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/rows"
)

// ProbeOfNew returns the probe that NewProbe returns, over record, a pointer
// to a zero struct.
func ProbeOfNew(record any) *Probe {
	allocateRelated(reflect.ValueOf(record).Elem())
	allocateLists(reflect.ValueOf(record).Elem())

	return ProbeOf(record)
}

func allocateRelated(record reflect.Value) {
	for _, field := range relatedRecords(record.Type()) {
		if at, err := record.FieldByIndexErr(field.Index); err == nil {
			at.Set(reflect.New(field.Type.Elem()))
		}
	}
}

// Each nullable JSON column of a list holds an empty one, so that a pointer to its V names it.
func allocateLists(record reflect.Value) {
	for _, field := range db.Fields(record.Type()) {
		value, err := record.FieldByIndexErr(field.Index)
		if err == nil && value.Kind() == reflect.Pointer && value.CanSet() && holdsList(value.Type().Elem()) {
			value.Set(reflect.New(value.Type().Elem()))
		}
	}
}

// Whether t is a db.JSON of a list.
func holdsList(t reflect.Type) bool {
	return t.Kind() == reflect.Struct && t.NumField() == 1 && t.Field(0).Name == "V" && t.Field(0).Type.Kind() == reflect.Slice
}

// The fields of t's relationships to one record. The related records' own relationships stay nil, so a model that
// relates to itself ends.
func relatedRecords(t reflect.Type) []reflect.StructField {
	var fields []reflect.StructField
	for _, field := range reflect.VisibleFields(t) {
		tag, ok := field.Tag.Lookup("model")
		isRecord := field.Type.Kind() == reflect.Pointer && field.Type.Elem().Kind() == reflect.Struct
		if ok && isRelationship(tag) && field.IsExported() && isRecord {
			fields = append(fields, field)
		}
	}

	return fields
}

// Related splits ptr, a pointer into the record of a relationship, such as
// &p.Author.Name, into the pointer to the relationship's field and the
// record's column: &p.Author and name. The relationship is nil when ptr
// points into no related record.
func (p *Probe) Related(ptr any) (relation any, column string, err error) {
	target := reflect.ValueOf(ptr)
	if target.Kind() != reflect.Pointer || target.IsNil() {
		return nil, "", nil
	}
	for _, field := range relatedRecords(p.value.Elem().Type()) {
		record, err := p.value.Elem().FieldByIndexErr(field.Index)
		if err != nil || record.IsNil() {
			continue
		}
		if named, found, err := ProbeOf(record.Interface()).find(target, false); found {
			return record.Addr().Interface(), named.Column, err
		}
	}

	return nil, "", nil
}

// ColumnIn returns the column that ptr, a pointer to a field of record,
// names, such as name for &p.Author.Name in p.Author.
func ColumnIn(record, ptr any) (string, error) {
	if reflect.ValueOf(record).IsNil() {
		return "", fmt.Errorf("its relationship holds no %s to name a column of: take both pointers from the value that the function receives", reflect.TypeOf(record).Elem())
	}
	field, err := ProbeOf(record).Resolve(ptr)

	return field.Column, err
}

// ColumnBy returns the column that field names over a probe of R.
func ColumnBy[R, V any](field func(record *R) *V) (string, error) {
	names, err := ColumnsBy(func(record *R) []any { return []any{field(record)} })
	if err != nil {
		return "", err
	}

	return names[0], nil
}

// ColumnsBy returns the columns that fields names over a probe of R.
func ColumnsBy[R any](fields func(record *R) []any) ([]string, error) {
	probe, record := NewProbe[R]()
	pointers, err := Declared(func() ([]any, error) { return fields(record), nil })
	if err != nil {
		return nil, err
	}
	var names []string
	var problems []error
	for _, ptr := range pointers {
		field, err := probe.Resolve(ptr)
		names, problems = append(names, field.Column), append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return nil, err
	}

	return names, nil
}

// RelatedColumns are the columns of Model, a relationship's records, that a
// host's function names, or the problem of that function.
type RelatedColumns struct {
	Model   reflect.Type
	Rows    rows.Model
	Names   []string
	Problem error
}

// RelatedBy returns the column that field names over a probe of R.
func RelatedBy[R, V any](field func(record *R) *V) RelatedColumns {
	return RelatedAllBy(func(record *R) []any { return []any{field(record)} })
}

// RelatedAllBy returns the columns that fields names over a probe of R.
func RelatedAllBy[R any](fields func(record *R) []any) RelatedColumns {
	names, err := ColumnsBy(fields)

	return RelatedColumns{Model: reflect.TypeFor[R](), Rows: rows.ModelOf[R](), Names: names, Problem: err}
}

// Name returns the first column's name, or "" without one.
func (c RelatedColumns) Name() string {
	if len(c.Names) == 0 {
		return ""
	}

	return c.Names[0]
}

// Check returns the problem of the function, or of one over another model
// than records, the relationship's.
func (c RelatedColumns) Check(records reflect.Type) error {
	if c.Problem == nil && c.Model != nil && c.Model != records {
		return fmt.Errorf("the function names a column of %s, but the relationship's records are %s", c.Model, records)
	}

	return c.Problem
}

// Declared returns what declare, which calls a host's function over a probe,
// returns. A pointer that the function takes through a record that the probe
// doesn't hold, such as &p.Author.Team.Name or &p.Tags[0].Name, is a problem
// at that line rather than a panic.
func Declared[T any](declare func() (T, error)) (declared T, err error) {
	defer func() {
		raised := recover()
		if raised == nil {
			return
		}
		site, ok := callsite.Raised()
		if fault, isRuntime := raised.(runtime.Error); ok && isRuntime && isMissingRecord(fault) {
			err = site.At(fmt.Errorf("it reads a record that its probe doesn't hold (%w): point through a single relationship to one record, as in &p.Author.Name, pass a function for a relationship to several, and use a computed column for what is further away", fault))
			return
		}
		panic(raised)
	}()

	return declare()
}

func isMissingRecord(fault runtime.Error) bool {
	return strings.Contains(fault.Error(), "nil pointer dereference") || strings.Contains(fault.Error(), "index out of range")
}
