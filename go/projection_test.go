package halogen

import (
	"context"
	"encoding/json/v2"
	"testing"

	"go.laravel.com/pagination"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type clerk struct {
	ID     int64  `json:"id"`
	Name   string `json:"name"`
	Salary int    `json:"salary"`
}

func TestAListsRowsHoldTheColumnsThatItShowsAlone(t *testing.T) {
	clerks := []clerk{{ID: 9007199254740993, Name: "An", Salary: 900}, {ID: 2, Name: "Bo", Salary: 800}}
	found := []any{&clerks[0], &clerks[1]}
	page := pagination.New(found, 5, pagination.Page{Number: 1, Size: 2}).Map(bind.BlankRow)
	rows := rowWriter{
		list: &bind.Table{}, columns: []string{"id", "name"},
		title: func(_ context.Context, row schema.ResourceRecord, record any) (err error) {
			row[schema.RecordTitle], err = json.Marshal("Clerk " + record.(*clerk).Name)
			return err
		},
	}
	for _, list := range []struct {
		whole bool
		want  string
	}{
		{false, `[{"$title":"Clerk An","id":"9007199254740993","name":"An"},{"$title":"Clerk Bo","id":2,"name":"Bo"}]`},
		{true, `[{"$title":"Clerk An","id":"9007199254740993","name":"An","salary":900},{"$title":"Clerk Bo","id":2,"name":"Bo","salary":800}]`},
	} {
		rows.whole = list.whole
		records, err := rows.write(t.Context(), page, found)
		if err != nil {
			t.Fatal(err)
		}
		got, err := json.Marshal(records.Paginator.Data, json.Deterministic(true))
		if err != nil {
			t.Fatal(err)
		}
		if string(got) != list.want {
			t.Errorf("the rows are\n%s\nnot\n%s", got, list.want)
		}
		if records.Paginator.Total != 5 || records.Paginator.LastPage != 3 || *records.Paginator.To != 2 {
			t.Errorf("the page reads as %+v", records.Paginator)
		}
	}
}
