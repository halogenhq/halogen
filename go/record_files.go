package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// recordFiles is the files that go with a record whose delete commits: those that the file fields of the panel's
// resources over its model stored and that the record holds. One stays while a row of the panel's resources still holds
// it.
type recordFiles struct {
	files []upload.RecordFile
	// The values that hold them, by field.
	values schema.ResourceRecord
	// The record's own row, which a soft delete keeps.
	row     *db.Query
	holders fileHolders
}

func (r *resource) recordFiles(ctx context.Context, record any) (*recordFiles, error) {
	// A store deletes its own.
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok || !r.records.inDatabase() {
		return nil, nil
	}
	disks := diskNames(config.From(ctx).Filesystems.Default)
	forms := panel.fileForms(r)
	files, values := map[upload.File]upload.RecordFile{}, schema.ResourceRecord{}
	for _, form := range forms {
		if form.modelType() != r.modelType() {
			continue
		}
		attributes, err := heldValues(ctx, form.resolved.inputs, r.model.Copy(record))
		if err != nil {
			return nil, err
		}
		stored, err := upload.RecordFiles(ctx, form.resolved.inputs, attributes)
		if err != nil {
			return nil, err
		}
		for _, file := range stored {
			values[file.Field] = attributes[file.Field]
			named := upload.File{Path: file.Path}
			named.Storage.Disk = disks.of(file.Storage.Disk)
			file.Stays = file.Stays || files[named].Stays
			files[named] = file
		}
	}
	maps.DeleteFunc(files, func(_ upload.File, file upload.RecordFile) bool { return file.Stays })
	if len(files) == 0 {
		return nil, nil
	}
	key, ok := bind.ColumnField(r.modelType(), r.resolved.keyColumn)
	if !ok {
		return nil, fmt.Errorf("halogen: the key %s is no column of %s", r.resolved.keyColumn, r.modelType().Name())
	}

	return &recordFiles{
		files:   slices.SortedFunc(maps.Values(files), func(a, b upload.RecordFile) int { return strings.Compare(a.Path, b.Path) }),
		values:  values,
		row:     db.Table(bind.TableOf(r.modelType())).Where(key.Column, "=", reflect.ValueOf(record).Elem().FieldByIndex(key.Index).Interface()),
		holders: holdersOf(disks, forms),
	}, nil
}

// fileForms is the forms that take files into the database: the resources', and own, such as a relation manager's.
func (p *panel) fileForms(own ...*resource) []*resource {
	return slices.DeleteFunc(slices.Concat(p.resources, own), func(form *resource) bool {
		return !form.records.inDatabase() || !slices.ContainsFunc(form.resolved.inputs, upload.TakesUploads)
	})
}

// keepHeld has the files that a save replaced stay while a row of the panel's resources, or of own, still holds them.
func (p *panel) keepHeld(settled *upload.Stored, own ...*resource) {
	settled.KeepHeld(func(ctx context.Context, files []upload.RecordFile) ([]upload.RecordFile, error) {
		return holdersOf(diskNames(config.From(ctx).Filesystems.Default), p.fileForms(own...)).unheld(ctx, files)
	})
}

// The record's attributes, with the related records of the repeaters and layouts that take files. It loads them into
// record, a copy.
func heldValues(ctx context.Context, inputs []bind.Input, record any) (schema.ResourceRecord, error) {
	takers := slices.DeleteFunc(slices.Clone(inputs), func(input bind.Input) bool { return !upload.TakesUploads(input) })
	if err := loadChildren(ctx, takers, record, false); err != nil {
		return nil, err
	}

	return wire.Record(record)
}

// deleteAfterCommit deletes the files once the transaction of deleted, the record's delete, commits, and dispatches
// FilesNotDeleted with those that couldn't be.
func (f *recordFiles) deleteAfterCommit(ctx context.Context, deleted RecordDeleted) error {
	if f == nil {
		return nil
	}

	return db.AfterCommit(ctx, func(ctx context.Context) error {
		// The record is gone, whether its request still waits for the answer or not.
		ctx = context.WithoutCancel(ctx)
		kept := f.delete(ctx)
		if len(kept) == 0 {
			return nil
		}
		changes, err := f.naming(kept)
		if err != nil {
			return err
		}

		return dispatchWrite(ctx, FilesNotDeleted{Panel: deleted.Panel, Resource: deleted.Resource, Key: deleted.Key, Title: deleted.Title, Actor: deleted.Actor, Changes: changes})
	})
}

func (f *recordFiles) delete(ctx context.Context) (kept []upload.RecordFile) {
	// Without an answer from the database, another record may hold them.
	unheld, err := f.unheld(ctx)
	if err != nil {
		laravel.Report(ctx, err)
		return f.files
	}
	for _, file := range unheld {
		if err := file.Storage.Use(ctx).Delete(ctx, file.Path); err != nil {
			laravel.Report(ctx, err)
			kept = append(kept, file)
		}
	}

	return kept
}

func (f *recordFiles) unheld(ctx context.Context) ([]upload.RecordFile, error) {
	if kept, err := f.row.Exists(ctx); err != nil || kept {
		return nil, err
	}

	return f.holders.unheld(ctx, f.files)
}

// fileHolders is the tables whose rows may hold a file.
type fileHolders []fileTable

func holdersOf(disks diskNames, forms []*resource) fileHolders {
	tables := fileTables{disks: disks, byName: map[string]fileTable{}}
	for _, form := range forms {
		tables.add(form.modelType(), form.resolved.inputs)
	}

	return slices.Collect(maps.Values(tables.byName))
}

func (h fileHolders) unheld(ctx context.Context, files []upload.RecordFile) ([]upload.RecordFile, error) {
	for _, table := range h {
		held, err := table.holdsAny(ctx, files)
		if err != nil {
			return nil, err
		}
		if !held {
			continue
		}
		var unheld []upload.RecordFile
		for _, file := range files {
			held, err := table.holdsAny(ctx, []upload.RecordFile{file})
			if err != nil {
				return nil, err
			}
			if !held {
				unheld = append(unheld, file)
			}
		}
		files = unheld
	}

	return files, nil
}

func (f *recordFiles) naming(files []upload.RecordFile) ([]FieldChange, error) {
	var changes []FieldChange
	for _, field := range slices.Sorted(maps.Keys(f.values)) {
		named := upload.Naming(f.values[field], files)
		if named == nil {
			continue
		}
		old, err := json.Marshal(named, json.Deterministic(true))
		if err != nil {
			return nil, err
		}
		changes = append(changes, FieldChange{Field: field, Old: old, New: []byte("null")})
	}

	return changes, nil
}

// diskNames is the default disk's name, which a field without a disk of its own stores on.
type diskNames string

func (d diskNames) of(disk string) string {
	if disk == "" {
		return string(d)
	}

	return disk
}

type fileTables struct {
	disks  diskNames
	byName map[string]fileTable
}

// add takes the columns of inputs, fields over model, that hold files, with those of the related records that the
// repeaters and layouts edit.
func (t fileTables) add(model reflect.Type, inputs []bind.Input) {
	name := bind.TableOf(model)
	table, ok := t.byName[name]
	if !ok {
		table = fileTable{name: name, disks: t.disks, columns: map[string]*fileColumn{}}
		t.byName[name] = table
	}
	for _, input := range inputs {
		if input.Field.Extra || !upload.TakesUploads(input) {
			continue
		}
		if input.Children != nil {
			t.add(input.Children.Relation.Related, input.Children.Inputs)
			continue
		}
		column := table.columns[input.Field.Column]
		if column == nil {
			column = &fileColumn{}
			table.columns[input.Field.Column] = column
		}
		column.add(t.disks, input, false)
	}
}

type fileTable struct {
	name    string
	disks   diskNames
	columns map[string]*fileColumn
}

// holdsAny looks at every row, whatever a resource's query scope, its tenant or its trash.
func (t fileTable) holdsAny(ctx context.Context, files []upload.RecordFile) (bool, error) {
	var conditions []string
	var args []any
	for _, name := range slices.Sorted(maps.Keys(t.columns)) {
		for _, file := range files {
			if sql, arg, ok := t.columns[name].holds(db.From(ctx).Dialect(), name, t.disks.of(file.Storage.Disk), file); ok {
				conditions, args = append(conditions, sql), append(args, arg)
			}
		}
	}
	if len(conditions) == 0 {
		return false, nil
	}

	return db.Table(t.name).WhereRaw("("+strings.Join(conditions, " or ")+")", args...).Exists(ctx)
}

type fileColumn struct {
	// The disks of a column that is one path, which an index finds.
	paths []string
	// The disks of a column that lists paths.
	lists []string
	// The disks and the directories of the files that a column's content or items name.
	texts []diskDirectory
}

type diskDirectory struct{ disk, directory string }

func (c *fileColumn) add(disks diskNames, input bind.Input, inItems bool) {
	if input.Upload != nil {
		disk := disks.of(input.Upload.Storage.Disk)
		switch {
		case inItems || input.Content != nil:
			c.texts = append(c.texts, diskDirectory{disk, input.Upload.Directory})
		case input.Upload.Multiple:
			c.lists = append(c.lists, disk)
		default:
			c.paths = append(c.paths, disk)
		}
	}
	if input.Items == nil {
		return
	}
	for _, kind := range input.Items.Kinds {
		for _, input := range kind.Inputs {
			c.add(disks, input, true)
		}
	}
}

// holds is the condition that the column holds file, stored on disk, with the value that it binds, unless none of its
// fields may: long text is read only for the files that its own fields store.
func (c *fileColumn) holds(d db.Dialect, column, disk string, file upload.RecordFile) (string, any, bool) {
	if slices.Contains(c.paths, disk) {
		return d.Quote(column) + " = ?", file.Path, true
	}
	if slices.Contains(c.lists, disk) || slices.Contains(c.texts, diskDirectory{disk, file.Directory}) {
		sql, arg := dialect.Contains(d, column, file.Name, false)
		return sql, arg, true
	}

	return "", nil, false
}
