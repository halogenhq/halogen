package callsite_test

import (
	"errors"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/callsite"
)

func declare() callsite.Site { return callsite.Here() }

func TestASiteIsTheFileAndTheLineOfTheHostsCall(t *testing.T) {
	site := declare()

	if got := site.String(); got != "callsite/callsite_test.go:11" {
		t.Errorf("the site is %q", got)
	}
	if got := (callsite.Site{}).String(); got != "" {
		t.Errorf("a site that nothing records is %q", got)
	}
}

func TestEachProblemNamesItsInnermostSiteThenItsOwners(t *testing.T) {
	inner, outer := declare(), callsite.Here()
	column := inner.At(errors.New("it has no field"))

	err := callsite.Within("the panel", outer.At(callsite.Within("its table", errors.Join(column, errors.New("it has no rows")))))

	want := []string{
		"callsite/callsite_test.go:11: the panel: its table: it has no field",
		"callsite/callsite_test.go:25: the panel: its table: it has no rows",
	}
	if got := strings.Split(err.Error(), "\n"); len(got) != 2 || got[0] != want[0] || got[1] != want[1] {
		t.Errorf("the report is\n%s", err)
	}
	if outer.At(nil) != nil || callsite.Within("the panel", nil) != nil {
		t.Error("no problem became one")
	}
}

func TestAnErrorOfSeveralCausesStaysOneProblem(t *testing.T) {
	cause := errors.New("cause")
	err := declare().At(errors.Join(cause))

	if !errors.Is(err, cause) {
		t.Errorf("%v lost its cause", err)
	}
}

func BenchmarkHere(b *testing.B) {
	for b.Loop() {
		declare()
	}
}
