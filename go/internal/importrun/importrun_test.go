package importrun

import "testing"

func TestARunIsAnImportsByItsThreeLabels(t *testing.T) {
	for _, run := range []struct {
		labels map[string]string
		is     bool
	}{
		{map[string]string{"import": "01JQ", "rows": "2", "list": "subscribers", "tenant": "1"}, true},
		{map[string]string{"import": "01JQ", "rows": "2"}, false},
		{map[string]string{"order": "7"}, false},
	} {
		if got := Is(run.labels); got != run.is {
			t.Errorf("Is(%v) = %t", run.labels, got)
		}
	}
}
