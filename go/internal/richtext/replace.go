package richtext

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"strings"

	"golang.org/x/net/html"
	"golang.org/x/net/html/atom"
)

// MergeTagValues gives each merge tag its value by its name: HTML that the
// application trusts, or else text, which the content escapes.
type MergeTagValues struct {
	Text, HTML func(name string) (string, bool)
}

func (v MergeTagValues) html(name string) string {
	if v.HTML != nil {
		if html, ok := v.HTML(name); ok {
			return html
		}
	}
	if v.Text != nil {
		if text, ok := v.Text(name); ok {
			return EscapeText(text)
		}
	}

	return EscapeText("{{ " + name + " }}")
}

// ReplaceNodes returns content, HTML that SanitizeHTML kept under rules, with
// each custom block replaced by its Render, and each merge tag by its value. A
// tag that the values don't know shows as {{ name }}.
func ReplaceNodes(ctx context.Context, content string, rules *Rules, mergeTags MergeTagValues) (string, error) {
	var rendered strings.Builder
	tokens := html.NewTokenizer(strings.NewReader(content))
	var skipping atom.Atom
	depth := 0
	for {
		kind := tokens.Next()
		if kind == html.ErrorToken {
			return rendered.String(), nil
		}
		raw := string(tokens.Raw())
		token := tokens.Token()
		if depth > 0 {
			switch {
			case kind == html.EndTagToken && token.DataAtom == skipping:
				depth--
			case kind == html.StartTagToken && token.DataAtom == skipping:
				depth++
			}
			continue
		}
		if kind != html.StartTagToken {
			rendered.WriteString(raw)
			continue
		}
		switch Attribute(token, "data-type") {
		case "customBlock":
			id := Attribute(token, "data-id")
			if block, ok := rules.Block(id); ok {
				html, err := block.Render(ctx, jsontext.Value(Attribute(token, "data-config")))
				if err != nil {
					return "", fmt.Errorf("the %s block: %w", id, err)
				}
				rendered.WriteString(html)
			}
			skipping, depth = atom.Div, 1
		case "mergeTag":
			rendered.WriteString(mergeTags.html(Attribute(token, "data-id")))
			skipping, depth = atom.Span, 1
		default:
			rendered.WriteString(raw)
		}
	}
}
