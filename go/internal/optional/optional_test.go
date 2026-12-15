package optional

import "testing"

func TestAZeroValueIsAbsent(t *testing.T) {
	if Of("") != nil || Of(false) != nil || Of(0) != nil {
		t.Error("a zero value has a pointer, want nil")
	}
	if got := Of("Title"); got == nil || *got != "Title" {
		t.Errorf("Of(Title) = %v, want a pointer to it", got)
	}
}

func TestAnAbsentValueReadsAsZero(t *testing.T) {
	if got := Value[string](nil); got != "" {
		t.Errorf("Value(nil) = %q, want none", got)
	}
	if !Value(new(true)) {
		t.Error("Value lost a set flag")
	}
}
