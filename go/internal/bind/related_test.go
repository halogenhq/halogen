package bind_test

import (
	"errors"
	"reflect"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
)

type team struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type person struct {
	ID        int64    `json:"id"`
	Name      string   `json:"name"`
	TeamID    int64    `json:"team_id"`
	Team      *team    `json:"team,omitzero" model:"belongs_to"`
	ManagerID *int64   `json:"manager_id"`
	Manager   *person  `json:"manager,omitzero" model:"belongs_to"`
	Reports   []person `json:"reports,omitzero" model:"has_many,foreign_key=manager_id"`
}

type essay struct {
	ID       int64   `json:"id"`
	Title    string  `json:"title"`
	AuthorID int64   `json:"author_id"`
	Author   *person `json:"author,omitzero" model:"belongs_to"`
	EditorID *int64  `json:"editor_id"`
	Editor   *person `json:"editor,omitzero" model:"belongs_to"`
	Notes    []note  `json:"notes,omitzero" model:"has_many"`
}

type note struct {
	ID      int64  `json:"id"`
	EssayID int64  `json:"essay_id"`
	Body    string `json:"body"`
}

func TestAPointerIntoARelatedRecordNamesItsRelationshipAndColumn(t *testing.T) {
	probe, e := bind.NewProbe[essay]()
	people, p := bind.NewProbe[person]()
	for _, c := range []struct {
		probe        *bind.Probe
		ptr          any
		name, column string
	}{
		{probe, &e.Author.Name, "author", "name"},
		{probe, &e.Editor.Name, "editor", "name"},
		// The record's first field shares its address.
		{probe, &e.Editor.ID, "editor", "id"},
		{people, &p.Manager.Name, "manager", "name"},
		{people, &p.Manager.TeamID, "manager", "team_id"},
	} {
		named, column, err := c.probe.Related(c.ptr)
		if err != nil || named == nil {
			t.Fatalf("%s.%s is %v, %v", c.name, c.column, named, err)
		}
		relation, err := c.probe.Relation(named)
		if err != nil || relation.Name != c.name || column != c.column {
			t.Errorf("%s.%s reads as %s.%s, %v", c.name, c.column, relation.Name, column, err)
		}
	}
	other, theirs := bind.NewProbe[essay]()
	for name, ptr := range map[string]any{"its own column": &e.Title, "another probe's": &theirs.Author.Name, "nothing": nil, "a value": 3} {
		if named, _, err := probe.Related(ptr); named != nil || err != nil {
			t.Errorf("%s relates %v, %v", name, named, err)
		}
	}
	if named, _, _ := other.Related(&theirs.Author.Name); named == nil {
		t.Error("a second probe holds no author of its own")
	}
}

func TestAColumnOfARelatedRecordIsntTheModelsOwn(t *testing.T) {
	probe, e := bind.NewProbe[essay]()

	_, err := probe.Resolve(&e.Author.Name)
	if err == nil || !strings.Contains(err.Error(), "itself, not the name column of its author relationship's record") {
		t.Errorf("the author's name resolves with %v", err)
	}
}

func TestAProbeHoldsOneLevelOfRelatedRecords(t *testing.T) {
	_, p := bind.NewProbe[person]()
	if p.Team == nil || p.Manager == nil || p.Manager.Manager != nil || p.Manager.Team != nil || p.Reports != nil {
		t.Errorf("the probe is %+v", p)
	}
}

func TestAnItemOfAListHoldsItsRelatedRecords(t *testing.T) {
	probe := bind.ItemProbeOf(reflect.TypeFor[essay]())
	item := probe.Value().(*essay)
	if item.Author == nil || item.Editor == nil {
		t.Errorf("the item is %+v", item)
	}
}

func TestAPointerThroughAMissingRecordIsAProblemAtItsLine(t *testing.T) {
	_, e := bind.NewProbe[essay]()
	for name, take := range map[string]func() any{
		"a relationship of a related record": func() any { return &e.Author.Team.Name },
		"one of several records":             func() any { return &e.Notes[0].Body },
	} {
		_, err := bind.Declared(func() (any, error) { return take(), nil })
		if err == nil || !strings.HasPrefix(err.Error(), "bind/related_test.go:") || !strings.Contains(err.Error(), "a record that its probe doesn't hold") {
			t.Errorf("%s fails with %v", name, err)
		}
	}
	if _, err := bind.ColumnBy(func(p *person) *string { return &p.Manager.Team.Name }); err == nil || !strings.HasPrefix(err.Error(), "bind/related_test.go:") {
		t.Errorf("a function through a missing record fails with %v", err)
	}
}

func TestAPanicOfAnotherKindGoesOn(t *testing.T) {
	cause := errors.New("cause")
	for name, declare := range map[string]func(){
		"a host's own": func() { panic(cause) },
		"a division's": func() { _ = 1 / len(cause.Error()[5:]) },
	} {
		func() {
			defer func() {
				if recover() == nil {
					t.Errorf("%s panic is swallowed", name)
				}
			}()
			_, _ = bind.Declared(func() (any, error) { declare(); return nil, nil })
		}()
	}
}

func TestAColumnIsNamedByAFunctionOrByItsRecord(t *testing.T) {
	_, e := bind.NewProbe[essay]()
	if column, err := bind.ColumnIn(e.Author, &e.Author.Name); column != "name" || err != nil {
		t.Errorf("the author's name is %q, %v", column, err)
	}
	if _, err := bind.ColumnIn(e.Author, &e.Editor.Name); err == nil {
		t.Error("the editor's name is a column of the author")
	}
	if _, err := bind.ColumnIn((*person)(nil), &e.Author.Name); err == nil {
		t.Error("a relationship without a record has a column")
	}
	columns, err := bind.ColumnsBy(func(n *note) []any { return []any{&n.Body, &n.EssayID} })
	if err != nil || strings.Join(columns, ",") != "body,essay_id" {
		t.Errorf("the note's columns are %v, %v", columns, err)
	}
	if columns, err := bind.ColumnsBy(func(*note) []any { return []any{new(string)} }); err == nil || columns != nil {
		t.Errorf("a pointer from elsewhere is %v, %v", columns, err)
	}
}
