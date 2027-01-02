package table

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/schema"
)

// Planner is a layout that shows a table's records in a row for each related
// record, such as a room or a person, over the hours of a day or the days of a
// week or a month, which the list offers beside its rows at ?layout=planner.
// The list reads the records of the days that it shows alone, under its
// search, filters and tab:
//
//	table.New(...).Planner(
//		table.NewPlanner(&v.StartsAt).
//			End(&v.EndsAt).
//			Relationship(&v.Practitioner, &v.Practitioner.Name).
//			Hours("08:00", "18:00"),
//	)
//
// An instant shows in the panel's time zone. A record that the user moves
// writes its start, its end by as much and the key of its row, as the table's
// editable cells do, through the form's fields of the same names: PATCH
// {panel}/{resource}/{key}/columns/{start} checks the policy's Update, the
// fields' access and rules and the record's version, and the record goes back
// when the write fails. In a table with a [Board] by the same column, a move
// to another row asks its CanMoveFunc too.
type Planner struct {
	span
	view        schema.PlannerView
	relation    any
	rows        func(*bind.Probe, bind.Field) (*bind.CellRelationship, error)
	limit       *int
	hours       *schema.PlannerHours
	row, moment reflect.Type
	unavailable func(ctx context.Context, keys []string, from, until any) ([]bind.UnavailableRow, error)
}

// Unavailable is a stretch of time that the row of a [Planner] isn't free, as
// its UnavailableFunc returns it: Row is the related record's key, and End the
// moment itself, or the last day for a planner of dates.
type Unavailable[K any, T time.Time | date.Date] struct {
	Row        K
	Start, End T
}

// NewPlanner returns a planner of the records from the moment that start
// holds, a column of instants or of dates. Relationship gives it its rows.
func NewPlanner[V any](start *V) *Planner {
	return &Planner{span: span{site: callsite.Here(), layout: "Planner", start: start}}
}

// End shows each record until the moment that end holds, of the start's type
// or a pointer to it, which the user also changes by resizing the record: the
// moment itself, or the last day for a column of dates. A record without one
// takes an hour, or a day.
func (p *Planner) End[V any](end *V) *Planner {
	p.end = end

	return p
}

// Relationship gives each record of a belongs-to relationship a row, named by
// title, a pointer to a column of it, as in
// Relationship(&v.Practitioner, &v.Practitioner.Name). A planner over a
// pointer column starts with the records without one. The rows are the first
// 50 by title, unless OptionsLimit sets another number, of the related model's
// resource in the panel, in its query scope, for a user whom it allows to
// ViewAny.
func (p *Planner) Relationship[R, V any](relation **R, title *V) *Planner {
	p.relation, p.rows = relation, cellRelationship(relation, title)

	return p
}

// OptionsLimit shows a row for at most the first limit related records,
// rather than 50.
func (p *Planner) OptionsLimit(limit int) *Planner {
	p.limit = &limit

	return p
}

// Title names each record by title, in place of the resource's record title.
func (p *Planner) Title[V any](title *V) *Planner {
	p.title = title

	return p
}

// Color draws the records in color, in place of the panel's primary color.
func (p *Planner) Color(color schema.Color) *Planner {
	p.color = color

	return p
}

// ColorFunc draws each record in the color that color returns for it, or in the
// planner's own for "":
//
//	table.NewPlanner(&v.StartsAt).ColorFunc(func(v *models.Visit) schema.Color { return v.Kind.Color() })
//
// The list runs it on the server, for each record, and its rows keep their
// look. Nobody reads a color alone, so the title says what it does.
func (p *Planner) ColorFunc[M any](color func(record *M) schema.Color) *Planner {
	p.colorBy(color)

	return p
}

// DefaultView opens the planner on view, in place of the day, or of the week
// for a column of dates, which has no day.
func (p *Planner) DefaultView(view schema.PlannerView) *Planner {
	p.view = view

	return p
}

// Hours shows the hours from one time of a day until another, in place of all
// of them, as in Hours("08:00", "18:00"). Midnight, "24:00", ends the day. The
// day widens for a record outside them.
func (p *Planner) Hours(from, until string) *Planner {
	p.hours = &schema.PlannerHours{From: from, Until: until}

	return p
}

// UnavailableFunc shades the time that a row isn't free, such as a person's
// leave or a room's repairs. It runs once for each page, with the keys of its
// rows and the first and the last moment that the planner shows: the last day
// for a column of dates, and otherwise the moment that the period ends. The
// shade refuses nothing:
//
//	func onLeave(ctx context.Context, people []int64, from, until time.Time) ([]table.Unavailable[int64, time.Time], error) {
//		leave, err := model.Query[models.Leave]().WhereIn("practitioner_id", people).
//			Where("starts_at", "<", until).Where("ends_at", ">", from).Get(ctx)
//		if err != nil {
//			return nil, err
//		}
//		away := make([]table.Unavailable[int64, time.Time], len(leave))
//		for i, l := range leave {
//			away[i] = table.Unavailable[int64, time.Time]{Row: l.PractitionerID, Start: l.StartsAt, End: l.EndsAt}
//		}
//		return away, nil
//	}
func (p *Planner) UnavailableFunc[K any, T time.Time | date.Date](unavailable func(ctx context.Context, rows []K, from, until T) ([]Unavailable[K, T], error)) *Planner {
	p.row, p.moment = reflect.TypeFor[K](), reflect.TypeFor[T]()
	p.unavailable = func(ctx context.Context, keys []string, from, until any) ([]bind.UnavailableRow, error) {
		rows := make([]K, 0, len(keys))
		for _, key := range keys {
			text, err := json.Marshal(key)
			if err != nil {
				return nil, err
			}
			if row, ok := bind.Decode(p.row, text); ok {
				rows = append(rows, row.Interface().(K))
			}
		}
		stretches, err := unavailable(ctx, rows, from.(T), until.(T))
		if err != nil {
			return nil, err
		}
		found := make([]bind.UnavailableRow, len(stretches))
		for i, stretch := range stretches {
			found[i] = bind.UnavailableRow{
				Key:  fmt.Sprint(stretch.Row),
				Time: schema.UnavailableTime{Start: wireMoment(stretch.Start), End: wireMoment(stretch.End)},
			}
		}

		return found, nil
	}

	return p
}

// WithoutMoves keeps each record at its time and in its row, which only its
// edit page then changes.
func (p *Planner) WithoutMoves() *Planner {
	p.withoutMoves = true

	return p
}

// Planner offers a [Planner] of the records beside the table's rows, which
// the user chooses from the View button.
func (t *Table) Planner(planner *Planner) *Table {
	t.planner = planner

	return t
}

func (t *Table) bindPlanner(probe *bind.Probe, table *bind.Table) error {
	if t.planner == nil {
		return nil
	}

	return t.planner.site.At(t.planner.bind(probe, table))
}

func (p *Planner) bind(probe *bind.Probe, table *bind.Table) error {
	if table.Cursor {
		return errors.New("its Planner shows every record of its days at once: remove CursorPaginate or InfiniteScroll, or the Planner")
	}
	bound, title, err := p.span.bind(probe)
	if err != nil {
		return err
	}
	if calendar := table.Calendar; calendar != nil && calendar.Start == bound.Start && calendar.End != "" && bound.End != "" && calendar.End != bound.End &&
		len(calendar.Editable) > 0 && len(bound.Editable) > 0 {
		return fmt.Errorf("its Calendar and its Planner both start a record at %s, and end it at %s and at %s: a move writes one end, so give both the same", bound.Start, calendar.End, bound.End)
	}
	rows, err := p.bindRows(probe, bound.Days)
	if err != nil {
		return err
	}
	if bound.Days && p.view == schema.PlannerViewDay {
		return fmt.Errorf("its Planner starts a record at %s, a column of dates, which have no hours for a day to show: open it on the week or the month", bound.Start)
	}
	hours, err := p.bindHours(bound)
	if err != nil {
		return err
	}
	view := cmp.Or(p.view, schema.PlannerViewDay)
	if p.view == "" && bound.Days {
		view = schema.PlannerViewWeek
	}
	table.Planner = &bind.Planner{Span: bound, Rows: rows, View: view, Unavailable: p.unavailable}
	table.Schema.Planner = &schema.Planner{
		Start: bound.Start, End: bound.End, Row: rows.Column, Title: title, Color: p.color, DefaultView: p.view, Hours: hours,
		WithoutMoves: onlyTrue(p.withoutMoves), WithoutTime: onlyTrue(bound.Days),
	}

	return nil
}

func (p *Planner) bindRows(probe *bind.Probe, days bool) (rows bind.LaneColumn, err error) {
	if p.relation == nil {
		return rows, errors.New("its Planner has no rows: set them with Relationship")
	}
	relation, err := probe.Relation(p.relation)
	if err != nil {
		return rows, fmt.Errorf("its Planner: %w", err)
	}
	column, ok := probe.Column(relation.ForeignKey)
	if relation.Kind != "belongs_to" || !ok {
		return rows, fmt.Errorf("its Planner has a row for each record of a belongs_to relationship, which %s isn't", relation.Name)
	}
	// The record's JSON carries the key, or the pointer doesn't resolve.
	if column, err = probe.Resolve(column.In(reflect.ValueOf(probe.Value()))); err != nil {
		return rows, fmt.Errorf("its Planner: %w", err)
	}
	related, err := p.rows(probe, column)
	if err != nil {
		return rows, fmt.Errorf("its Planner: %w", err)
	}
	if p.limit != nil && *p.limit < 1 {
		return rows, fmt.Errorf("its Planner shows %d rows: it shows one at least", *p.limit)
	}
	if p.unavailable != nil {
		key, err := bind.ColumnOf(relation.Related, relation.OwnerKey)
		if err != nil {
			return rows, fmt.Errorf("its Planner: %w", err)
		}
		moment := reflect.TypeFor[time.Time]()
		if days {
			moment = reflect.TypeFor[date.Date]()
		}
		if p.row != key.Type || p.moment != moment {
			return rows, fmt.Errorf("its Planner's UnavailableFunc takes the rows as []%s and the period as %s, but its rows are %s, whose key is a %s, and its columns hold a %s: write it over []%s and %s", p.row, p.moment, relation.Related.Name(), key.Type, moment, key.Type, moment)
		}
	}

	return bind.LaneColumn{Column: column.Column, Editable: bind.Editable{Relationship: related}, Nullable: column.Type.Kind() == reflect.Pointer, Limit: p.limit}, nil
}

func (p *Planner) bindHours(span bind.Span) (*schema.PlannerHours, error) {
	if p.hours == nil {
		return nil, nil
	}
	if span.Days {
		return nil, fmt.Errorf("its Planner starts a record at %s, a column of dates, which have no hours: remove Hours", span.Start)
	}
	hours := *p.hours
	if hours.Until == "00:00" {
		hours.Until = "24:00"
	}
	for _, hour := range []string{p.hours.From, p.hours.Until} {
		if _, err := time.Parse("15:04", hour); len(hour) != len("15:04") || err != nil && hour != "24:00" {
			return nil, fmt.Errorf("its Planner shows the hours from %q until %q: write each as a time of the day, such as %q", p.hours.From, p.hours.Until, "08:00")
		}
	}
	if hours.From >= hours.Until {
		return nil, fmt.Errorf("its Planner's hours end at %s, which isn't after %s, when they start", hours.Until, hours.From)
	}

	return &hours, nil
}

func wireMoment(moment any) string {
	if at, ok := moment.(time.Time); ok {
		return at.UTC().Format(time.RFC3339Nano)
	}

	return fmt.Sprint(moment)
}
