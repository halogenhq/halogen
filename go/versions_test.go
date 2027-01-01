package halogen

import (
	"errors"
	"testing"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/etag"
	"halogenhq.dev/halogen/schema"
)

func TestAWriteRunsAtTheVersionThatItsRequestNames(t *testing.T) {
	tag := func(key string, version schema.StoredVersion) string {
		written, err := etag.Of(key, version)
		if err != nil {
			t.Fatal(err)
		}
		return written
	}
	own := tag("5", schema.IntVersion(3))
	for name, test := range map[string]struct{ named, want string }{
		"any version":               {"*", ""},
		"the record's number":       {own, "3"},
		"the record's text":         {tag("5", schema.StringVersion("2027-01-01T00:00:00Z")), "2027-01-01T00:00:00Z"},
		"one tag of a few":          {tag("6", schema.IntVersion(9)) + ", " + own, "3"},
		"another record's tag":      {tag("6", schema.IntVersion(3)), noVersion},
		"a weak tag":                {"W/" + own, noVersion},
		"a tag of something else":   {`"3"`, noVersion},
		"a version without its tag": {"3", noVersion},
	} {
		if got, err := expectedVersion(test.named, "5"); err != nil || got != test.want {
			t.Errorf("%s runs at %q (%v), not %q", name, got, err, test.want)
		}
	}
	for _, named := range []string{"", " "} {
		if _, err := expectedVersion(named, "5"); !errors.Is(err, errVersionMissing) || web.StatusOf(err) != 428 {
			t.Errorf("a request that names %q answers %v, not a 428", named, err)
		}
	}
}
