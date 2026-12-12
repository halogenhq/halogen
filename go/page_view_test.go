package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"
)

// shelve is archive under a name of its own.
type shelve struct{ archive }

func (shelve) Definition(d *action.Definition[entry, struct{}]) *action.Definition[entry, struct{}] {
	return d.Name("put-away")
}

func TestAnEntryShowsTheActionOfItsTypeWhateverItsName(t *testing.T) {
	shown := func(e *entry) *infolist.Infolist {
		return infolist.New(infolist.NewTextEntry(&e.Title).SuffixAction[shelve]())
	}
	resource := func() *halogen.Resource[entry, user] {
		return halogen.NewResource[entry, user]().
			Policy(open[entry]()).
			Table(func(e *entry) *table.Table { return table.New(table.NewTextColumn(&e.Title)) }).
			Infolist(shown)
	}

	if err := resource().RecordActions(action.NewRecordAction(shelve{})).Boot(); err != nil {
		t.Fatal(err)
	}
	err := resource().RecordActions(action.NewRecordAction(archive{})).Boot()
	if want := "its infolist's title entry shows the halogen_test.shelve action, which isn't one of its record actions"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error doesn't say %q:\n%v", want, err)
	}
}
