package models

import "testing"

func TestSlugDropsWhatLaravelsSlugDrops(t *testing.T) {
	for text, want := range map[string]string{
		"Rust 1.92: what changed":                   "rust-192-what-changed",
		"Inside a mechanical keyboard's controller": "inside-a-mechanical-keyboards-controller",
		"Year-end editors' social":                  "year-end-editors-social",
		"Rust on the ESP32-C6, a field guide":       "rust-on-the-esp32-c6-a-field-guide",
		"Open Source":                               "open-source",
		"snake_case and  spaces":                    "snake-case-and-spaces",
		"Mail us @ the newsroom":                    "mail-us-at-the-newsroom",
		"Phở in Hà Nội":                             "phở-in-hà-nội",
	} {
		if got := Slug(text); got != want {
			t.Errorf("Slug(%q) = %q, want %q", text, got, want)
		}
	}
}
