package halogen_test

import (
	"context"
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/table"
)

type discarded struct {
	ID        int64
	Title     string
	DeletedAt *time.Time
}

func TestTrashRequiresAColumnAndRecoveryPolicy(t *testing.T) {
	resource := func() *halogen.Resource[discarded, user] {
		return panels.NewResource[discarded]().Policy(open[discarded]()).Table(func(d *discarded) *table.Table {
			return table.New(table.NewTextColumn(&d.Title)).Filters(table.NewTrashedFilter())
		})
	}
	plain := resource().RecordActions(action.NewRestoreAction(), action.NewForceDeleteAction())
	soft := resource().SoftDeletes(func(d *discarded) **time.Time { return &d.DeletedAt })
	for r, want := range map[*halogen.Resource[discarded, user]][]string{
		plain: {"TrashedFilter needs SoftDeletes", "restore needs SoftDeletes", "force-delete needs SoftDeletes"},
		resource().AfterForceDelete(func(context.Context, *discarded) error { return nil }): {"it has a hook of its trash, but keeps none"},
		soft: {"SoftDeletes needs Restore and ForceDelete on its policy, which lacks Restore and ForceDelete: add what is missing"},
	} {
		err := hooks(r).Boot()
		for _, part := range want {
			if err == nil || !strings.Contains(err.Error(), part) {
				t.Errorf("boot error = %v, want %q", err, part)
			}
		}
	}
}
