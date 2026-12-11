package models

import (
	"strings"
	"unicode"

	"go.laravel.com/str"
)

// Slug returns the slug of text as Laravel's Str::slug writes it, which The
// Forge's Rust edition keeps too: it drops the characters that are neither
// letters, digits, spaces nor separators, where str.Slug splits a word at
// them, so "Rust 1.92: what changed" is rust-192-what-changed, where
// str.Slug alone gives rust-1-92-what-changed, and it spells an @ as at.
func Slug(text string) string {
	kept := strings.Map(func(r rune) rune {
		if unicode.IsLetter(r) || unicode.IsDigit(r) || unicode.IsSpace(r) || r == '-' || r == '_' {
			return r
		}
		return -1
	}, strings.ReplaceAll(text, "@", " at "))

	return str.Slug(kept)
}
