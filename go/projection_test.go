package halogen

import (
	"encoding/json/v2"
	"errors"
	"reflect"
	"testing"

	"go.laravel.com/pagination"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// A salary refuses to be written, so that a list that reads it fails.
type salary int

func (salary) MarshalJSON() ([]byte, error) { return nil, errors.New("a hidden column was read") }

type clerk struct {
	ID     int64  `json:"id"`
	Name   string `json:"name"`
	Salary salary `json:"salary"`
}

func TestAListsRowsAreWrittenFromTheColumnsThatItShowsAlone(t *testing.T) {
	clerks := []clerk{{ID: 9007199254740993, Name: "An", Salary: 900}, {ID: 2, Name: "Bo", Salary: 800}}
	page := pagination.New(clerks, 5, pagination.Page{Number: 1, Size: 2}).Map(bind.BlankRow[clerk])
	rows := rowWriter{
		model: reflect.TypeFor[clerk](), list: &bind.Table{}, columns: []string{"id", "name"},
		title: func(row schema.ResourceRecord, record any) (err error) {
			row[schema.RecordTitle], err = json.Marshal("Clerk " + record.(*clerk).Name)
			return err
		},
	}
	records, err := rows.write(page, []any{&clerks[0], &clerks[1]})
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(records.Paginator.Data, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"$title":"Clerk An","id":"9007199254740993","name":"An"},{"$title":"Clerk Bo","id":2,"name":"Bo"}]`
	if string(got) != want {
		t.Errorf("the rows are\n%s\nnot\n%s", got, want)
	}
	if records.Paginator.Total != 5 || records.Paginator.LastPage != 3 || *records.Paginator.To != 2 {
		t.Errorf("the page reads as %+v", records.Paginator)
	}

	rows.whole = true
	if _, err := rows.write(page, []any{&clerks[0], &clerks[1]}); err == nil {
		t.Error("a list without projection leaves the salary out")
	}
}
