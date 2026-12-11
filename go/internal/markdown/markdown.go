// Package markdown renders the short Markdown of a field's hint, helper text
// and slots to sanitized HTML on the server, as CommonMark with
// strikethrough: goldmark renders it with no raw HTML, and bluemonday keeps
// what user content may hold, each link with rel="noopener noreferrer
// nofollow".
package markdown

import (
	"bytes"
	"regexp"
	"strings"

	"github.com/microcosm-cc/bluemonday"
	"github.com/yuin/goldmark"
	"github.com/yuin/goldmark/ast"
	"github.com/yuin/goldmark/extension"
	"github.com/yuin/goldmark/parser"
	"github.com/yuin/goldmark/renderer/html"
	"github.com/yuin/goldmark/text"
	"github.com/yuin/goldmark/util"
)

// rel is the rel of every link.
const rel = "noopener noreferrer nofollow"

var renderer = goldmark.New(
	goldmark.WithExtensions(extension.Strikethrough),
	goldmark.WithParserOptions(parser.WithASTTransformers(util.Prioritized(links{}, 100))),
	// Raw HTML passes to the policy, which keeps what is safe, as CommonMark
	// and Rust's renderer have it.
	goldmark.WithRendererOptions(html.WithUnsafe()),
)

var policy = func() *bluemonday.Policy {
	policy := bluemonday.UGCPolicy()
	policy.AllowAttrs("rel").Matching(regexp.MustCompile("^" + rel + "$")).OnElements("a")

	return policy
}()

// links gives each link its rel.
type links struct{}

// Transform sets the rel of the document's links.
func (links) Transform(document *ast.Document, _ text.Reader, _ parser.Context) {
	_ = ast.Walk(document, func(node ast.Node, entering bool) (ast.WalkStatus, error) {
		if entering && (node.Kind() == ast.KindLink || node.Kind() == ast.KindAutoLink) {
			node.SetAttributeString("rel", []byte(rel))
		}
		return ast.WalkContinue, nil
	})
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

	return policy.Sanitize(html)
}

// Sanitize returns html with only what the policy keeps, as HTML keeps it
// of rendered Markdown.
func Sanitize(html string) string {
	return policy.Sanitize(html)
}
