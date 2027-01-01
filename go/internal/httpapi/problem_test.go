package httpapi

import "testing"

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
