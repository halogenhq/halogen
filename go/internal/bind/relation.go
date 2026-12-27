package bind

import (
	"cmp"
	"fmt"
	"iter"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/model"
)

// Relation is a model's relationship that a builder named by a pointer to
// its field of the probe, read from the field's model tag as Laravel Go
// reads it.
type Relation struct {
	// Name is the relationship's name, which its builders and the wire use,
	// such as author for Author.
	Name string
	// Kind is the tag's kind, such as belongs_to or belongs_to_many.
	Kind string
	// Related is the related model's type.
	Related reflect.Type
	// Scope names the related model's query scope.
	Scope string
	// JoinTable, ParentColumn and RelatedColumn identify the join of a
	// belongs-to-many, a morph-to-many or a morphed-by-many relationship:
	// the join table, its column of the probe's record's key and its column
	// of the related record's key.
	JoinTable, ParentColumn, RelatedColumn string
	// ForeignKey is a belongs-to relationship's column of the probe's model,
	// which holds the related record's key: the tag's foreign_key, or the
	// relationship's name and _id. Of a has-one or has-many relationship, it
	// is the related model's column that holds the probe's record's local
	// key: the tag's foreign_key, or the probe's model's name and _id. Of a
	// morph-one or morph-many relationship, it is the morph name and _id.
	ForeignKey string
	// OwnerKey is a belongs-to relationship's column of the related model
	// that the foreign key holds: the tag's owner_key, or its key's column.
	OwnerKey string
	// LocalKey is a has-one, has-many, morph-one or morph-many relationship's
	// column of the probe's model that the related records' foreign key
	// holds: the tag's local_key, or its key's column.
	LocalKey string
	// Morph is a polymorphic relationship's name, the tag's name, such as
	// commentable, whose _type and _id columns point back at a record.
	Morph string
	// Through names a has-one-through or has-many-through relationship's
	// two hops: the probe's model's relationship to the intermediate model,
	// and that model's relationship to the related model.
	Through []string
	// FieldName is the relationship's field of the model, such as Author.
	FieldName string
	// Index is the relationship's field's index path in the model.
	Index []int
	// OfMany is whether a has-one relationship picks its record among several,
	// by the tag's of_many.
	OfMany bool
}

// Relation returns the relationship that ptr, a pointer to a field of the
// probe tagged model:"…", names. It fails on a pointer outside the probe, to
// a field without a model tag, or to an aggregate such as model:"count".
func (p *Probe) Relation(ptr any) (Relation, error) {
	target := reflect.ValueOf(ptr)
	if target.Kind() != reflect.Pointer || target.IsNil() {
		return Relation{}, fmt.Errorf("%T isn't a pointer to a relationship's field of the %s that the function receives", ptr, p.Model())
	}
	model := p.value.Elem().Type()
	for _, field := range reflect.VisibleFields(model) {
		value, err := p.value.Elem().FieldByIndexErr(field.Index)
		if err != nil || !field.IsExported() || field.Anonymous {
			continue
		}
		if value.Type() != target.Type().Elem() || value.Addr().UnsafePointer() != target.UnsafePointer() {
			continue
		}
		relation, ok, err := relationOf(model, field)
		if !ok {
			return Relation{}, fmt.Errorf("%s.%s isn't a relationship: tag it model:\"belongs_to\" or another relationship's kind", p.Model(), field.Name)
		}
		if err != nil {
			return Relation{}, err
		}
		if name := jsonName(model, field.Index); name != relation.Name {
			return Relation{}, fmt.Errorf("%s's %s relationship is %q in JSON: tag it json:\"%s,omitzero\", the name its fields use", p.Model(), relation.Name, name, relation.Name)
		}

		return relation, nil
	}

	return Relation{}, fmt.Errorf("a field of type %s isn't a relationship of %s: pass a pointer to one of its relationships' fields, such as &p.Author", target.Type().Elem(), p.Model())
}

// Any other tag is an aggregate's or a join row's.
func isRelationship(tag string) bool {
	kind, _, _ := strings.Cut(tag, ",")

	return kind != "count" && kind != "join" && !strings.Contains(kind, "=")
}

// relationOf reads the relationship that field of model declares in its
// model tag, with the defaults that Laravel Go gives what the tag leaves
// out, and whether field declares one.
func relationOf(model reflect.Type, field reflect.StructField) (Relation, bool, error) {
	tag, ok := field.Tag.Lookup("model")
	kind, options, _ := strings.Cut(tag, ",")
	if !ok || !isRelationship(tag) {
		return Relation{}, false, nil
	}
	relation := Relation{Name: db.ColumnName(field.Name), Kind: kind, Related: field.Type, FieldName: field.Name, Index: field.Index}
	for relation.Related.Kind() == reflect.Pointer || relation.Related.Kind() == reflect.Slice {
		relation.Related = relation.Related.Elem()
	}
	tagged := map[string]string{}
	for option := range strings.SplitSeq(options, ",") {
		key, value, _ := strings.Cut(option, "=")
		tagged[key] = value
	}
	relation.Scope, relation.OfMany, relation.Morph = tagged["scope"], tagged["of_many"] != "", tagged["name"]
	own, related := db.ColumnName(model.Name()), db.ColumnName(relation.Related.Name())
	switch kind {
	case "belongs_to_many":
		names := []string{own, related}
		slices.Sort(names)
		relation.JoinTable = cmp.Or(tagged["table"], strings.Join(names, "_"))
		relation.ParentColumn = cmp.Or(tagged["parent_column"], own+"_id")
		relation.RelatedColumn = cmp.Or(tagged["related_column"], related+"_id")
	case "morph_to_many":
		relation.JoinTable = cmp.Or(tagged["table"], db.TableName(relation.Morph))
		relation.ParentColumn = relation.Morph + "_id"
		relation.RelatedColumn = cmp.Or(tagged["related_column"], related+"_id")
	case "morphed_by_many":
		relation.JoinTable = cmp.Or(tagged["table"], db.TableName(relation.Morph))
		relation.ParentColumn = cmp.Or(tagged["parent_column"], own+"_id")
		relation.RelatedColumn = relation.Morph + "_id"
	case "belongs_to":
		relation.ForeignKey = cmp.Or(tagged["foreign_key"], relation.Name+"_id")
		relation.OwnerKey = tagged["owner_key"]
		if relation.OwnerKey == "" {
			key, err := KeyColumn(relation.Related)
			if err != nil {
				return Relation{}, true, err
			}
			relation.OwnerKey = key
		}
	case "has_one", "has_many", "morph_one", "morph_many":
		relation.ForeignKey = cmp.Or(tagged["foreign_key"], own+"_id")
		if relation.Morph != "" {
			relation.ForeignKey = relation.Morph + "_id"
		}
		relation.LocalKey = tagged["local_key"]
		if relation.LocalKey == "" {
			key, err := KeyColumn(model)
			if err != nil {
				return Relation{}, true, err
			}
			relation.LocalKey = key
		}
	case "has_one_through", "has_many_through":
		relation.Through = strings.Split(tagged["through"], ".")
	}

	return relation, true, nil
}

// RelationNamed returns the relationship of model named name, such as
// agenda_items for AgendaItems.
func RelationNamed(model reflect.Type, name string) (Relation, error) {
	for _, field := range reflect.VisibleFields(model) {
		if !field.IsExported() || field.Anonymous || db.ColumnName(field.Name) != name {
			continue
		}
		if relation, ok, err := relationOf(model, field); ok {
			return relation, err
		}
	}

	return Relation{}, fmt.Errorf("%s has no %s relationship", model.Name(), name)
}

// MorphType returns the type column that keeps r's rows to those of a record
// of owner, the model that declares r: a morph-one or morph-many
// relationship's column of the related model, or a morph-to-many or
// morphed-by-many relationship's column of the join table, with the morph
// name that it holds for that record. It is the zero TypeColumn for any other
// kind.
func (r Relation) MorphType(owner reflect.Type) TypeColumn {
	switch r.Kind {
	case "morph_one", "morph_many", "morph_to_many":
		return TypeColumn{Column: r.Morph + "_type", Name: MorphName(owner)}
	case "morphed_by_many":
		return TypeColumn{Column: r.Morph + "_type", Name: MorphName(r.Related)}
	}

	return TypeColumn{}
}

// MorphName is what a polymorphic relationship's type column holds for a
// record of the model t, as Laravel Go's model.MorphName gives it: its
// MorphName method's name, or its type's name in snake case.
func MorphName(t reflect.Type) string {
	if named, ok := reflect.New(t).Interface().(interface{ MorphName() string }); ok {
		return named.MorphName()
	}

	return db.ColumnName(t.Name())
}

// Count returns the attribute that holds the number of records that
// relation, a relationship of the probe's model, relates to each record: its
// name and _count, such as comments_count, which Laravel Go's WithCount
// loads into the model's field tagged model:"count" and named for the
// relationship and Count. It fails when the model has no such field, naming
// the field to add.
func (p *Probe) Count(relation Relation) (Field, error) {
	model := p.value.Elem().Type()
	name := relation.Name + "_count"
	for _, field := range reflect.VisibleFields(model) {
		tag, ok := field.Tag.Lookup("model")
		if !ok || tag != "count" || db.ColumnName(field.Name) != name {
			continue
		}
		if json := jsonName(model, field.Index); json != name {
			return Field{}, fmt.Errorf("%s.%s is %q in JSON: tag it json:\"%s,omitzero\", the name its column uses", p.Model(), field.Name, json, name)
		}

		return Field{Column: name, Index: field.Index, Type: field.Type}, nil
	}

	return Field{}, fmt.Errorf("%s has no field for the count of its %s: add %sCount *int64 `json:\"%s,omitzero\" model:\"count\"`", p.Model(), relation.Name, relation.FieldName, name)
}

// Aggregate returns the attribute that holds fn, an aggregate of the
// records that relation relates to each record, of the related model's
// column, which Laravel Go's WithExists, WithSum, WithAvg, WithMax and
// WithMin load into the model's field tagged model:"fn=relation.column", or
// model:"exists=relation" for exists. Its name is the relationship's, then
// fn, then the column: author_exists, comments_sum_votes. It fails when the
// model has no such field, naming the field to add.
func (p *Probe) Aggregate(relation Relation, fn, column string) (Field, error) {
	model := p.value.Elem().Type()
	tag, name := fn+"="+relation.Name, relation.Name+"_"+fn
	if column != "" {
		tag, name = tag+"."+column, name+"_"+column
	}
	for _, field := range reflect.VisibleFields(model) {
		if kind, _, _ := strings.Cut(field.Tag.Get("model"), ","); kind != tag {
			continue
		}
		if json := jsonName(model, field.Index); json != name {
			return Field{}, fmt.Errorf("%s.%s is %q in JSON: tag it json:\"%s,omitzero\", the name its column uses", p.Model(), field.Name, json, name)
		}

		return Field{Column: name, Index: field.Index, Type: field.Type}, nil
	}
	kind := map[string]string{"exists": "*bool", "sum": "*int64", "avg": "*float64"}[fn]
	if of, err := ColumnOf(relation.Related, column); err == nil {
		switch fn {
		case "sum":
			kind = "*" + sumType(ValueType(of.Type))
		case "max", "min":
			kind = "*" + ValueType(of.Type).String()
		}
	}

	return Field{}, fmt.Errorf("%s has no field for the %s of its %s: add %s %s `json:\"%s,omitzero\" model:\"%s\"`", p.Model(), fn, relation.Name, fieldName(name), kind, name, tag)
}

// A sum takes its column's type, but the database widens an integer's and a
// float's, which the column's own size could overflow.
func sumType(column reflect.Type) string {
	switch column.Kind() {
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64,
		reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64:
		return "int64"
	case reflect.Float32, reflect.Float64:
		return "float64"
	}

	return column.String()
}

func fieldName(column string) string {
	var name strings.Builder
	for word := range strings.SplitSeq(column, "_") {
		if word == "id" {
			name.WriteString("ID")
			continue
		}
		if word != "" {
			name.WriteString(strings.ToUpper(word[:1]) + word[1:])
		}
	}

	return name.String()
}

// BelongsToKeys returns the columns of the model t that hold the key of a
// belongs-to relationship, in the order of its fields.
func BelongsToKeys(t reflect.Type) []string {
	var keys []string
	for relation := range BelongsTo(t) {
		keys = append(keys, relation.ForeignKey)
	}

	return keys
}

// MorphToKeys returns the columns of each morph_to relationship of the model
// t, its type's and its key's, by which its record is looked up, in the order
// of its fields.
func MorphToKeys(t reflect.Type) [][]string {
	var keys [][]string
	for _, field := range reflect.VisibleFields(t) {
		tag, ok := field.Tag.Lookup("model")
		if kind, _, _ := strings.Cut(tag, ","); ok && field.IsExported() && kind == "morph_to" {
			name := db.ColumnName(field.Name)
			keys = append(keys, []string{name + "_type", name + "_id"})
		}
	}

	return keys
}

// BelongsTo returns the belongs-to relationships of the model t, in the order
// of its fields, each with its name, its foreign key, the related model and
// the column of it that the foreign key holds, "" for a model without a key.
func BelongsTo(t reflect.Type) iter.Seq[Relation] {
	return func(yield func(relation Relation) bool) {
		for _, field := range reflect.VisibleFields(t) {
			tag, ok := field.Tag.Lookup("model")
			kind, options, _ := strings.Cut(tag, ",")
			if !ok || !field.IsExported() || kind != "belongs_to" {
				continue
			}
			relation := Relation{Name: db.ColumnName(field.Name), Kind: kind, Related: field.Type, FieldName: field.Name, Index: field.Index}
			for relation.Related.Kind() == reflect.Pointer {
				relation.Related = relation.Related.Elem()
			}
			relation.ForeignKey = relation.Name + "_id"
			for option := range strings.SplitSeq(options, ",") {
				switch name, value, _ := strings.Cut(option, "="); name {
				case "foreign_key":
					relation.ForeignKey = value
				case "owner_key":
					relation.OwnerKey = value
				}
			}
			if relation.OwnerKey == "" {
				relation.OwnerKey, _ = KeyColumn(relation.Related)
			}
			if !yield(relation) {
				return
			}
		}
	}
}

// RecordOf returns the model of a relationship's records: element, or the model
// that it embeds beside its join row.
func RecordOf(element reflect.Type) reflect.Type {
	for i := range element.NumField() {
		if element.Field(i).Tag.Get("model") != "join" {
			continue
		}
		for j := range element.NumField() {
			if element.Field(j).Anonymous {
				return element.Field(j).Type
			}
		}
	}

	return element
}

// HoldsJoinRow reports whether element embeds its model beside a join row.
func HoldsJoinRow(element reflect.Type) bool {
	return RecordOf(element) != element
}

// KeyColumn returns the column of the key of the model t.
func KeyColumn(t reflect.Type) (string, error) {
	key, err := model.KeyField(t)
	if err != nil {
		return "", err
	}
	for _, field := range db.Fields(t) {
		if slices.Equal(field.Index, key.Index) {
			return field.Column, nil
		}
	}

	return "", fmt.Errorf("%s's ID is no column", t.Name())
}

// TableOf returns the table of the model t, as Laravel Go names it: its
// TableName, or its name in snake case and in the plural.
func TableOf(t reflect.Type) string {
	if named, ok := reflect.New(t).Interface().(interface{ TableName() string }); ok {
		return named.TableName()
	}

	return db.TableName(t.Name())
}

// Table returns the table of the probe's model.
func (p *Probe) Table() string {
	return TableOf(p.value.Elem().Type())
}

// ColumnOf returns the column named column of the model t, which must be
// named so in JSON too, as the list reads a related record's attributes.
func ColumnOf(t reflect.Type, column string) (Field, error) {
	for _, field := range db.Fields(t) {
		if field.Column != column {
			continue
		}
		if name := jsonName(t, field.Index); name != column {
			return Field{}, fmt.Errorf("%s's %s column is %q in JSON: tag it json:%q", t.Name(), column, name, column)
		}

		return Field{Column: column, Index: field.Index, Type: t.FieldByIndex(field.Index).Type}, nil
	}

	return Field{}, fmt.Errorf("%s has no %s column", t.Name(), column)
}
