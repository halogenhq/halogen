package table

import (
	"errors"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

type nesting struct {
	bound    func(probe *bind.Probe) (*bind.Tree, error)
	maxDepth *int
}

// Tree shows each record under the one that parent, a belongs-to relationship
// of the model to itself, names, in the table's default sort and on one page.
// A search, a filter and another sort list the records flat:
//
//	table.New(...).WithoutPagination().DefaultSort(&c.Position, table.SortDirectionAsc).Tree(&c.Parent)
//
// With [Table.Reorderable], the user also drags a record under another one,
// which writes the parent through the form's [form.TreeSelect] of the column
// and needs the policy's Update beside its Reorder.
func (t *Table) Tree[R any](parent **R) *Table {
	t.nesting.bound = func(probe *bind.Probe) (*bind.Tree, error) {
		found, err := probe.Relation(parent)
		if err != nil {
			return nil, err
		}
		if found.Kind != "belongs_to" || reflect.TypeFor[R]() != probe.Type() {
			return nil, fmt.Errorf("%s's %s isn't a belongs_to relationship of %s to itself", probe.Model(), found.Name, probe.Model())
		}
		bound, err := bind.NewTree(rows.ModelOf[R](), found.ForeignKey)
		if err == nil && bound.Key.Column != found.OwnerKey {
			err = fmt.Errorf("%s's %s names its parent by %s, where a tree reads its key", probe.Model(), found.Name, found.OwnerKey)
		}
		return bound, err
	}

	return t
}

// MaxDepth is the most levels of the table's [Table.Tree], counted from 1 for
// the records without a parent. It holds for a move and for the form's tree
// select of the parent, and records that are deeper already still show.
func (t *Table) MaxDepth(levels int) *Table {
	t.nesting.maxDepth = &levels

	return t
}

func (o nesting) bind(probe *bind.Probe, table *bind.Table) error {
	if o.bound == nil {
		if o.maxDepth != nil {
			return errors.New("its MaxDepth counts the levels of a tree: add Tree to the table")
		}
		return nil
	}
	bound, err := o.bound(probe)
	if err != nil {
		return fmt.Errorf("its Tree: %w", err)
	}
	table.Tree, table.Schema.Tree = bound, &schema.TableTree{}
	var problems []error
	if o.maxDepth != nil {
		if *o.maxDepth < 1 {
			problems = append(problems, fmt.Errorf("its MaxDepth(%d) leaves no level: give it 1 or more", *o.maxDepth))
		}
		bound.MaxDepth, table.Schema.Tree.MaxDepth = *o.maxDepth, new(int64(*o.maxDepth))
	}
	for _, refused := range []struct {
		has bool
		why string
	}{
		{table.Schema.WithoutPagination == nil, "its Tree needs every record on one page: add WithoutPagination or ClientSide"},
		{len(table.Tabs) > 0, "its Tree shows every record under its parent, and a tab shows some of them: remove Tabs or Tree"},
		{len(table.Groups) > 0, "its Tree puts each record under its parent, and a group under its own heading: remove Groups or Tree"},
		{table.Schema.ContentGrid != nil || table.Schema.ColumnsLayout != nil, "its Tree nests rows, and a card has none: remove the cards' layout or Tree"},
		{table.Expansion != nil, "its Tree opens what stands under a row, and Expand the row itself: remove one of them"},
		{table.Reorder != nil && table.Board != nil, "its Tree puts the records in order under each parent, and its Board in one order of its own: remove Reorderable or one of them"},
	} {
		if refused.has {
			problems = append(problems, errors.New(refused.why))
		}
	}

	return errors.Join(problems...)
}
