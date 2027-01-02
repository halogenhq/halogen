package signature_test

import (
	"context"
	"testing"

	"halogenhq.dev/halogen/internal/signature"
)

type record struct{}

type versioner interface{ Version(record *record) string }

type installer interface {
	Install(ctx context.Context) error
}

type fits struct{}

func (fits) Version(*record) string        { return "1" }
func (fits) Install(context.Context) error { return nil }

type nearly struct{}

func (nearly) Version(record) int { return 1 }
func (nearly) Install() error     { return nil }

// The version of a client that the store holds, which is no record's.
type client struct{}

func (*client) Version() string { return "2026-11-04" }

type store struct{ *client }

func TestAMethodOfAnotherSignatureIsNamedWithTheOneToWrite(t *testing.T) {
	want := "an Install method that the panel can't call: give it the signature Install(ctx context.Context) error"
	for got, want := range map[string]string{
		signature.Mismatch[installer](nearly{}, "Install(ctx context.Context) error"):            want,
		signature.Mismatch[installer](fits{}, "Install(ctx context.Context) error") + "fits":     "fits",
		signature.Mismatch[installer](store{}, "Install(ctx context.Context) error") + "without": "without",
		signature.Mismatch[installer](nil, "Install(ctx context.Context) error") + "nil":         "nil",
	} {
		if got != want {
			t.Errorf("the problem is %q, not %q", got, want)
		}
	}
}

func TestANameThatAnotherMethodMayHaveIsNamedByItsTypes(t *testing.T) {
	want := "a Version method that the panel can't call: give it the signature Version(record *record) string"
	if got := signature.MismatchOfShared[versioner](nearly{}, "Version(record *record) string"); got != want {
		t.Errorf("the problem is %q, not %q", got, want)
	}
	for _, value := range []any{fits{}, store{&client{}}, client{}} {
		if got := signature.MismatchOfShared[versioner](value, "Version(record *record) string"); got != "" {
			t.Errorf("%T has %q", value, got)
		}
	}
}
