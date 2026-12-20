package table_test

import (
	"context"
	"encoding/json/v2"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type gathering struct {
	ID            int64  `json:"id"`
	Title         string `json:"title"`
	ReservedSeats int64  `json:"reserved_seats"`
	Capacity      *int64 `json:"capacity"`
}

func TestABarCarriesItsMaximumAndColors(t *testing.T) {
	probe, g := bind.NewProbe[gathering]()
	bound, err := table.New(table.NewProgressColumn(&g.ReservedSeats).
		MaxValue(100).
		Color(schema.ColorInfo).
		LowerIsBetter().
		Thresholds(table.ProgressThreshold(50, schema.ColorGray), table.ProgressThreshold(100, schema.ColorWarning)).
		Placeholder("Not started").
		Sortable()).BindTable(probe, "title")
	if err != nil {
		t.Fatal(err)
	}
	encoded, err := json.Marshal(bound.Schema.Columns[0], json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		`"component":"ProgressColumn"`, `"maxValue":100`, `"color":"info"`, `"placeholder":"Not started"`, `"sortable":true`,
		`"thresholds":[{"color":"gray","from":50},{"color":"warning","from":75},{"color":"warning","from":100}]`,
	} {
		if !strings.Contains(string(encoded), want) {
			t.Errorf("the column is %s, without %s", encoded, want)
		}
	}
}

func TestARowCarriesItsOwnMaximumUnlessItsColumnIsWithheld(t *testing.T) {
	adminAlone := func() auth.Ability[member] {
		return func(_ context.Context, user *member) error { return auth.Allow(user.Admin) }
	}
	capacity := int64(80)
	tests := map[string]struct {
		build    func(g *gathering) *table.Table
		capacity *int64
		want     string
	}{
		"its column's": {
			func(g *gathering) *table.Table {
				return table.New(table.NewProgressColumn(&g.ReservedSeats).Max(&g.Capacity))
			},
			&capacity, `{"reserved_seats":80}`,
		},
		"none of a missing value": {
			func(g *gathering) *table.Table {
				return table.New(table.NewProgressColumn(&g.ReservedSeats).Max(&g.Capacity))
			},
			nil, "",
		},
		"a hidden column's": {
			func(g *gathering) *table.Table {
				return table.New(table.NewProgressColumn(&g.ReservedSeats).Max(&g.Capacity), table.NewTextColumn(&g.Capacity).Hidden())
			},
			&capacity, "",
		},
		"a column's that the user may not see": {
			func(g *gathering) *table.Table {
				return table.New(table.NewProgressColumn(&g.ReservedSeats).Max(&g.Capacity), table.NewTextColumn(&g.Capacity).VisibleFor(adminAlone))
			},
			&capacity, "",
		},
		"its function's": {
			func(g *gathering) *table.Table {
				return table.New(table.NewProgressColumn(&g.ReservedSeats).MaxFunc(func(g *gathering) float64 { return float64(*g.Capacity) / 2 }))
			},
			&capacity, `{"reserved_seats":40}`,
		},
		"none of a function's zero": {
			func(g *gathering) *table.Table {
				return table.New(table.NewProgressColumn(&g.ReservedSeats).MaxFunc(func(*gathering) float64 { return 0 }))
			},
			&capacity, "",
		},
		"every record's, which its schema carries": {
			func(g *gathering) *table.Table {
				return table.New(table.NewProgressColumn(&g.ReservedSeats).MaxValue(60))
			},
			&capacity, "",
		},
	}
	for name, test := range tests {
		t.Run(name, func(t *testing.T) {
			probe, g := bind.NewProbe[gathering]()
			bound, err := test.build(g).BindTable(probe, "title")
			if err != nil {
				t.Fatal(err)
			}
			list, _, err := bound.For(auth.WithUser(t.Context(), &member{ID: 2}))
			if err != nil {
				t.Fatal(err)
			}
			row := schema.ResourceRecord{}
			if err := list.Row(t.Context(), wire.NewWriter(), &gathering{ID: 1, ReservedSeats: 6, Capacity: test.capacity}, row); err != nil {
				t.Fatal(err)
			}
			if got := string(row[schema.MaxValues]); got != test.want {
				t.Errorf("the row's maximums are %s, want %s", got, test.want)
			}
		})
	}
}

func TestABarRefusesWhatItCantFill(t *testing.T) {
	tests := map[string]struct {
		build func(g *gathering) *table.ProgressColumn
		want  string
	}{
		"no maximum": {
			func(g *gathering) *table.ProgressColumn { return table.NewProgressColumn(&g.ReservedSeats) },
			"nothing says what fills the reserved_seats bar",
		},
		"a maximum of zero": {
			func(g *gathering) *table.ProgressColumn { return table.NewProgressColumn(&g.ReservedSeats).MaxValue(0) },
			"the reserved_seats bar fills at a number above zero, not at 0",
		},
		"text": {
			func(g *gathering) *table.ProgressColumn { return table.NewProgressColumn(&g.Title).MaxValue(10) },
			"the title bar shows a number, which a string isn't",
		},
		"a maximum of text": {
			func(g *gathering) *table.ProgressColumn {
				return table.NewProgressColumn(&g.ReservedSeats).Max(&g.Title)
			},
			"fills at a number, which the title column, whose type is string, doesn't hold",
		},
		"another model's function": {
			func(g *gathering) *table.ProgressColumn {
				return table.NewProgressColumn(&g.ReservedSeats).MaxFunc(func(*story) float64 { return 1 })
			},
			"write it over *gathering",
		},
		"a share below zero": {
			func(g *gathering) *table.ProgressColumn {
				return table.NewProgressColumn(&g.ReservedSeats).MaxValue(1).Thresholds(table.ProgressThreshold(-1, schema.ColorDanger))
			},
			"in percent, not from -1",
		},
	}
	for name, test := range tests {
		t.Run(name, func(t *testing.T) {
			probe, g := bind.NewProbe[gathering]()
			_, err := table.New(test.build(g)).BindTable(probe, "title")
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the table binds with %v, want %q", err, test.want)
			}
		})
	}
}
