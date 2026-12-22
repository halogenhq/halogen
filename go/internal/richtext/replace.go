package richtext

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"strings"

	"golang.org/x/net/html"
	"golang.org/x/net/html/atom"
)

// ReplaceNodes returns content, HTML that SanitizeHTML kept under rules, with
// each custom block replaced by its Render, and each merge tag by what
// mergeTag returns for its name, which the HTML escapes. A tag that a nil
// mergeTag or mergeTag itself doesn't know shows as {{ name }}.
func ReplaceNodes(ctx context.Context, content string, rules *Rules, mergeTag func(name string) (string, bool)) (string, error) {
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
			name := Attribute(token, "data-id")
			value, ok := "", false
			if mergeTag != nil {
				value, ok = mergeTag(name)
			}
			if !ok {
				value = "{{ " + name + " }}"
			}
			rendered.WriteString(EscapeText(value))
			skipping, depth = atom.Span, 1
		default:
			rendered.WriteString(raw)
		}
	}
}
