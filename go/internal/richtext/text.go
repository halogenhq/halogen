package richtext

import (
	"regexp"
	"slices"
	"strings"

	"golang.org/x/net/html"
)

var (
	endsLine   = []string{"p", "h1", "h2", "h3", "h4", "h5", "h6", "li", "tr", "blockquote", "pre", "summary", "figcaption", "div"}
	emptyLines = regexp.MustCompile(`\n{3,}`)
)

// Text returns the words of content, HTML that a page shows, with a line for
// each block and without the addresses of its links and images.
func Text(content string) string {
	var text strings.Builder
	tokens := html.NewTokenizer(strings.NewReader(SanitizeHTML(content, nil)))
	for {
		switch tokens.Next() {
		case html.ErrorToken:
			return strings.TrimSpace(emptyLines.ReplaceAllString(text.String(), "\n\n"))
		case html.TextToken:
			text.Write(tokens.Text())
		case html.EndTagToken:
			if name, _ := tokens.TagName(); slices.Contains(endsLine, string(name)) {
				text.WriteByte('\n')
			}
		case html.StartTagToken, html.SelfClosingTagToken:
			if name, _ := tokens.TagName(); string(name) == "br" {
				text.WriteByte('\n')
			}
		}
	}
}
