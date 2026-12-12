package bind

import (
	"slices"
	"testing"
)

func TestAQueuedExportKeepsTheColumnsThatItsRequestChose(t *testing.T) {
	asked := Sheet{
		{Name: "title", Label: "Title", Selected: true},
		{Name: "fee", Label: "Fee", Selected: true},
		{Name: "excerpt", Label: "Excerpt"},
	}
	chosen, _, ok := asked.Select(nil)
	if !ok || !slices.Equal(chosen.Names(), []string{"title", "fee"}) {
		t.Fatalf("the dialog's defaults choose %v", chosen.Names())
	}
	frozen := chosen.Names()

	if kept, ok := asked.Frozen(frozen); !ok || !slices.Equal(kept.Names(), frozen) {
		t.Errorf("the same sheet keeps %v, %v", kept.Names(), ok)
	}
	// A user who no longer sees the fee gets no file whose rows hold it
	// under the header of the columns they see now.
	withoutFee := Sheet{asked[0], asked[2]}
	if kept, ok := withoutFee.Frozen(frozen); ok {
		t.Errorf("a sheet without the fee keeps %v", kept.Names())
	}
	// Defaults that changed since don't change the choice.
	defaults := Sheet{asked[0], {Name: "fee", Label: "Fee"}, {Name: "excerpt", Label: "Excerpt", Selected: true}}
	if kept, ok := defaults.Frozen(frozen); !ok || !slices.Equal(kept.Names(), frozen) {
		t.Errorf("a sheet whose defaults changed keeps %v, %v", kept.Names(), ok)
	}
	// A column moved before another writes its cells elsewhere.
	moved := Sheet{asked[1], asked[0], asked[2]}
	if kept, ok := moved.Frozen(frozen); ok {
		t.Errorf("a sheet whose columns moved keeps %v", kept.Names())
	}
}
