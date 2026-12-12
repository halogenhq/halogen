// Package markdown renders the short Markdown of a field's hint, helper text
// and slots, of a column's or an entry's text, and of a notification's body,
// to HTML on the server, as CommonMark with strikethrough, and tables in a
// notification's, which keeps what the rich editor's allow-list keeps, as
// Rust's renderer has it.
package markdown

import (
	"bytes"
	"strings"

	"github.com/yuin/goldmark"
	"github.com/yuin/goldmark/extension"
	"github.com/yuin/goldmark/renderer/html"

	"halogenhq.dev/halogen/richcontent"
)

var renderer = goldmark.New(
	goldmark.WithExtensions(extension.Strikethrough),
	// Raw HTML passes to the allow-list, which keeps what is safe, as
	// CommonMark and Rust's renderer have it.
	goldmark.WithRendererOptions(html.WithUnsafe()),
)

// documents renders a notification's body, which may hold GitHub's tables.
var documents = goldmark.New(
	goldmark.WithExtensions(extension.Strikethrough, extension.Table),
	goldmark.WithRendererOptions(html.WithUnsafe()),
)

// Document renders source, a notification's body, to sanitized HTML, its
// paragraphs and tables kept, each block ending its line as CommonMark's
// reference renderer ends it.
func Document(source string) string {
	var rendered bytes.Buffer
	if err := documents.Convert([]byte(source), &rendered); err != nil {
		// goldmark fails only on its writer's errors, which a buffer has none of.
		panic(err)
	}

	return Sanitize(rendered.String())
}

// HTML renders source to sanitized HTML. A single paragraph loses its <p>,
// as a line of text beside a label or under an input reads.
func HTML(source string) string {
	var rendered bytes.Buffer
	if err := renderer.Convert([]byte(source), &rendered); err != nil {
		// goldmark fails only on its writer's errors, which a buffer has none of.
		panic(err)
	}
	html := strings.TrimSpace(rendered.String())
	if inner, ok := strings.CutPrefix(html, "<p>"); ok {
		if inner, ok := strings.CutSuffix(inner, "</p>"); ok && !strings.Contains(inner, "<p>") {
			html = inner
		}
	}

	return Sanitize(html)
}

// Sanitize returns html with only what the rich editor's default allow-list
// keeps, each link with rel="noopener noreferrer nofollow".
func Sanitize(html string) string {
	return richcontent.SanitizeHTML(html, nil)
}
