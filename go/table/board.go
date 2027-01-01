package table

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"reflect"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Board is a layout that groups a table's records into columns, one for
// each value of a column, which the list offers beside its rows at
// ?layout=board. Its cards take the title, the badge and the image that the
// table's columns give a phone's cards:
//
//	table.New(...).Board(table.NewBoard(&p.Stage).Columns(models.Stages...))
//
// A card that the user moves to another column writes the model's column as
// a [SelectColumn]'s cell does, through the form's field of the same name:
// PATCH {panel}/{resource}/{key}/columns/{name} checks the policy's Update,
// the field's access and rules and the record's version, and the card goes
// back when the write fails. The cards of one column change places in a
// [Table.Reorderable] table, whose board has a column for every value.
type Board struct {
	site     callsite.Site
	choice   *SelectColumn
	hasOnes  bool
	limit    *int
	colors   []schema.ValueColor
	icons    []schema.ValueIcon
	canMove  func(field bind.Field) func(ctx context.Context, record any, to jsontext.Value) error
	moves    reflect.Type
	callback *bind.Callback
}

// NewBoard returns a board by field's column, text or a number, with the
// columns that Columns or Relationship set. A pointer column's board starts
// with the records without a value.
func NewBoard[V any](field *V) *Board {
	return &Board{site: callsite.Here(), choice: NewSelectColumn(field)}
}

// Columns shows a column for each of values, such as each constant of an enum
// type, in this order, headed by their Label method. The board leaves out the
// records of any other value.
func (b *Board) Columns[E i18n.Labeled[T], T i18n.Words](values ...E) *Board {
	b.choice.EnumOptions(values...)
	b.hasOnes = b.hasOnes || len(values) > 0

	return b
}

// Relationship shows a column for each record of a belongs-to relationship,
// headed by title, a pointer to a column of it, as in
// Relationship(&p.Stage, &p.Stage.Name): the first 50 by title, unless
// OptionsLimit sets another number, of the related model's resource in the
// panel, in its query scope, for a user whom it allows to ViewAny.
func (b *Board) Relationship[R, V any](relation **R, title *V) *Board {
	b.choice.Relationship(relation, title)
	b.hasOnes = true

	return b
}

// OptionsLimit shows a column for at most the first limit records of a
// relationship, rather than 50.
func (b *Board) OptionsLimit(limit int) *Board {
	b.limit = &limit

	return b
}

// Colors sets the color of the columns by their value, as
// table.ValueColor(models.StageDraft, schema.ColorWarning) gives each.
func (b *Board) Colors(colors ...schema.ValueColor) *Board {
	b.colors = append(b.colors, colors...)

	return b
}

// EnumColors colors the column of each of values, such as each constant of an enum
// type, by their Color method.
func (b *Board) EnumColors[E schema.Colored](values ...E) *Board {
	return b.Colors(bind.EnumColors(values)...)
}

// Icons sets the icon before the columns' labels by their value, as
// table.ValueIcon(models.StageReady, schema.IconCheck) gives each.
func (b *Board) Icons(icons ...schema.ValueIcon) *Board {
	b.icons = append(b.icons, icons...)

	return b
}

// EnumIcons shows the icon of each of values, such as each constant of an
// enum type, from their Icon method.
func (b *Board) EnumIcons[E schema.Iconed](values ...E) *Board {
	return b.Icons(bind.EnumIcons(values)...)
}

// CanMoveFunc decides whether the user may move a record from one value of
// the column to another, after the policy's Update and over the record as
// the write locks it. The message of an auth.Deny tells the user why the
// card went back:
//
//	table.NewBoard(&p.Stage).CanMoveFunc(func(ctx context.Context, user *models.User, post *models.Post, from, to models.Stage) error {
//		if to == models.StageReady && !user.IsEditor() {
//			return auth.Deny("Only an editor marks a post ready.")
//		}
//		return nil
//	})
func (b *Board) CanMoveFunc[M, V, U any](canMove func(ctx context.Context, user *U, record *M, from, to V) error) *Board {
	b.moves = reflect.TypeFor[V]()
	b.callback = &bind.Callback{Model: reflect.TypeFor[M](), User: reflect.TypeFor[U]()}
	b.canMove = func(field bind.Field) func(ctx context.Context, record any, to jsontext.Value) error {
		return func(ctx context.Context, record any, to jsontext.Value) error {
			next, ok := bind.Decode(b.moves, to)
			// The form's rules refuse a value that isn't the column's.
			if !ok {
				return nil
			}
			from := reflect.ValueOf(record).Elem().FieldByIndex(field.Index)
			if reflect.DeepEqual(from.Interface(), next.Interface()) {
				return nil
			}
			user := auth.User[U](ctx)
			if user == nil {
				return auth.Allow(false)
			}
			return canMove(ctx, user, rows.As[M](record), from.Interface().(V), next.Interface().(V))
		}
	}

	return b
}

// Board offers a [Board] of the records beside the table's rows, which the
// user chooses from the View button.
func (t *Table) Board(board *Board) *Table {
	t.board = board

	return t
}

func (t *Table) bindBoard(probe *bind.Probe, table *bind.Table) error {
	if t.board == nil {
		return nil
	}

	return t.board.site.At(t.board.bind(probe, table))
}

func (b *Board) bind(probe *bind.Probe, table *bind.Table) error {
	if !b.hasOnes {
		return errors.New("its Board has no columns: set them with Columns or Relationship")
	}
	if table.Cursor {
		return errors.New("its Board loads more of each column on its own: remove CursorPaginate or InfiniteScroll, or the Board")
	}
	column, err := b.choice.bind(probe)
	if err != nil {
		return callsite.Within("its Board", err)
	}
	switch {
	case b.limit == nil:
	case column.editable.Relationship == nil:
		return errors.New("its Board calls OptionsLimit, which counts related records: call Relationship")
	case *b.limit < 1:
		return fmt.Errorf("its Board shows %d related records: it shows one at least", *b.limit)
	}
	field := column.source.field
	choice := column.builtin.SelectColumn
	shown := &schema.Board{Column: field.Column}
	for _, option := range choice.Options {
		lane := schema.BoardColumn{Value: option.Value, Label: option.Label}
		for _, mapped := range b.colors {
			if bind.ValueText(mapped.Value) == option.Value {
				lane.Color = mapped.Color
			}
		}
		for _, mapped := range b.icons {
			if bind.ValueText(mapped.Value) == option.Value {
				lane.Icon = mapped.Icon
			}
		}
		shown.Columns = append(shown.Columns, lane)
	}
	bound := &bind.Board{LaneColumn: bind.LaneColumn{Column: field.Column, Editable: *column.editable, Nullable: field.Type.Kind() == reflect.Pointer, Limit: b.limit}}
	bound.Editable.Label, bound.Editable.Message = column.base.Label, bind.MessageOf(column.label)
	if b.canMove != nil {
		if b.moves != field.Type {
			return fmt.Errorf("its Board's CanMoveFunc moves a record between two %s, but the %s column holds a %s: write it over %s", b.moves, field.Column, field.Type, field.Type)
		}
		bound.CanMove, bound.Callback = b.canMove(field), b.callback
	}
	table.Board, table.Schema.Board = bound, shown
	adjust(table, bind.TableAdjustment{Part: bind.TableBoard, Options: column.options.Messages()})

	return nil
}
