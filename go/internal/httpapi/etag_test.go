package httpapi

import (
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestATagIsStrongOpaqueAndNamesItsRecordAndVersion(t *testing.T) {
	tag, err := ETag("12", schema.IntVersion(3))
	if err != nil {
		t.Fatal(err)
	}
	if tag[0] != '"' || tag[len(tag)-1] != '"' {
		t.Fatalf("%s is quoted", tag)
	}
	for _, c := range tag[1 : len(tag)-1] {
		if c != 0x21 && (c < 0x23 || c > 0x7e) {
			t.Fatalf("%s is made of RFC 9110's etagc", tag)
		}
	}
	other, err := ETag("13", schema.StringVersion("2026-12-13 10:00:00"))
	if err != nil {
		t.Fatal(err)
	}
	asked := ParseIfMatch(tag + ", " + other)
	if version, ok := asked.VersionOf("12", schema.IntVersion(4)); !ok || version.String() != "3" {
		t.Errorf("the tag of 12 names %v", version)
	}
	if version, ok := asked.VersionOf("13", schema.IntVersion(4)); !ok || version.String() != "2026-12-13 10:00:00" {
		t.Errorf("the tag of 13 names %v", version)
	}
	if _, ok := asked.VersionOf("14", schema.IntVersion(4)); ok {
		t.Error("a tag of another record names 14")
	}
}

func TestAStarMatchesTheCurrentVersionAndAWeakTagNone(t *testing.T) {
	if version, ok := ParseIfMatch(" * ").VersionOf("12", schema.IntVersion(4)); !ok || version.String() != "4" {
		t.Errorf("* names %v", version)
	}
	tag, _ := ETag("12", schema.IntVersion(3))
	for _, header := range []string{"W/" + tag, `"someone else's"`, `garbage, "`} {
		if _, ok := ParseIfMatch(header).VersionOf("12", schema.IntVersion(3)); ok {
			t.Errorf("%s names a version", header)
		}
	}
}

func TestIfNoneMatchComparesWeakly(t *testing.T) {
	tag, _ := ETag("12", schema.IntVersion(3))
	older, _ := ETag("12", schema.IntVersion(2))
	for header, fails := range map[string]bool{tag: true, `"x", W/` + tag: true, "*": true, older: false} {
		if NoneMatchFails(header, tag) != fails {
			t.Errorf("If-None-Match: %s matches: %v", header, !fails)
		}
	}
}

func TestADottedKeyIsAJSONPointerWithItsSegmentsEscaped(t *testing.T) {
	for key, pointer := range map[string]string{"title": "/title", "items.0.name": "/items/0/name", "a/b.c~d": "/a~1b/c~0d", "": ""} {
		if got := Pointer(key); got != pointer {
			t.Errorf("Pointer(%q) = %q, want %q", key, got, pointer)
		}
	}
}

func TestAProblemLeavesOutADetailThatItsTitleSays(t *testing.T) {
	if problem := New(404, "Not Found"); problem.Detail != "" || problem.Title != "Not Found" {
		t.Errorf("%+v", problem)
	}
	if problem := New(413, "Too large"); problem.Title != "Payload Too Large" || problem.Detail != "Too large" {
		t.Errorf("%+v", problem)
	}
}
