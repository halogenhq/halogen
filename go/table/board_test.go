package table_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type phase string

const (
	phasePitch phase = "pitch"
	phaseReady phase = "ready"
)

func (p phase) Label() string { return strings.ToUpper(string(p)) }

type card struct {
	ID    int64  `json:"id"`
	Title string `json:"title"`
	Phase phase  `json:"phase"`
	Next  *phase `json:"next"`
}

type editor struct{ ID int64 }

func (e editor) AuthIdentifier() string  { return strconv.FormatInt(e.ID, 10) }
func (editor) AuthPassword() string      { return "" }
func (editor) AuthRememberToken() string { return "" }

func TestABoardShowsAColumnForEachOfItsValues(t *testing.T) {
	probe, c := bindProbe[card]()
	bound, err := table.New(table.NewTextColumn(&c.Title)).
		Board(table.NewBoard(&c.Phase).
			Columns(phasePitch, phaseReady).
			Colors(table.ValueColor(phasePitch, schema.ColorGray)).
			Icons(table.ValueIcon(phaseReady, schema.IconCheck))).
		BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(bound.Schema.Board)
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"column":"phase","columns":[{"color":"gray","label":"PITCH","value":"pitch"},{"icon":"check","label":"READY","value":"ready"}]}`; string(got) != want {
		t.Errorf("the board is %s, want %s", got, want)
	}
	if lanes := bound.Board.Lanes(nil); len(lanes) != 2 || lanes[0].Key() != "pitch" {
		t.Errorf("the lanes are %+v", lanes)
	}
}

func TestANullableColumnsBoardStartsWithTheRecordsWithoutAValue(t *testing.T) {
	probe, c := bindProbe[card]()
	bound, err := table.New(table.NewTextColumn(&c.Title)).Board(table.NewBoard(&c.Next).Columns(phaseReady)).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	lanes := bound.Board.Lanes(nil)
	if len(lanes) != 2 || lanes[0].Value != nil || bound.Board.Constraint(lanes[0]).Op != bind.ConstraintNull {
		t.Errorf("the lanes are %+v", lanes)
	}
}

func TestABoardRefusesWhatItCantShow(t *testing.T) {
	for problem, build := range map[string]func(c *card) *table.Table{
		"its Board has no columns": func(c *card) *table.Table {
			return table.New(table.NewTextColumn(&c.Title)).Board(table.NewBoard(&c.Phase))
		},
		"its Board calls OptionsLimit, which counts related records": func(c *card) *table.Table {
			return table.New(table.NewTextColumn(&c.Title)).Board(table.NewBoard(&c.Phase).Columns(phaseReady).OptionsLimit(5))
		},
		"its Board loads more of each column on its own": func(c *card) *table.Table {
			return table.New(table.NewTextColumn(&c.Title)).CursorPaginate().Board(table.NewBoard(&c.Phase).Columns(phaseReady))
		},
		"its Board's CanMoveFunc moves a record between two string": func(c *card) *table.Table {
			return table.New(table.NewTextColumn(&c.Title)).Board(table.NewBoard(&c.Phase).Columns(phaseReady).
				CanMoveFunc(func(context.Context, *editor, *card, string, string) error { return nil }))
		},
	} {
		probe, c := bindProbe[card]()
		if _, err := build(c).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), problem) {
			t.Errorf("the table binds without %q: %v", problem, err)
		}
	}
}

func TestAMoveAsksItsRuleUnlessTheValueStays(t *testing.T) {
	probe, c := bindProbe[card]()
	asked := 0
	bound, err := table.New(table.NewTextColumn(&c.Title)).
		Board(table.NewBoard(&c.Phase).Columns(phasePitch, phaseReady).
			CanMoveFunc(func(_ context.Context, _ *editor, _ *card, from, to phase) error {
				asked++
				if from == phasePitch && to == phaseReady {
					return auth.Deny("Edit it first.")
				}
				return nil
			})).
		BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	ctx := auth.WithUser(t.Context(), &editor{ID: 1})
	move := func(from phase, to string) error {
		return bound.Board.CanMove(ctx, &card{Phase: from}, jsontext.Value(`"`+to+`"`))
	}
	if err := move(phasePitch, "ready"); err == nil || !strings.Contains(err.Error(), "Edit it first.") {
		t.Errorf("a pitch moves to ready with %v", err)
	}
	if err := move(phaseReady, "pitch"); err != nil {
		t.Error(err)
	}
	if err := move(phaseReady, "ready"); err != nil || asked != 2 {
		t.Errorf("a card that stays asks its rule: %d times, %v", asked, err)
	}
}
