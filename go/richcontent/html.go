package richcontent

import (
	"encoding/json/jsontext"
	"regexp"
	"slices"
	"strings"

	"github.com/microcosm-cc/bluemonday"
	"golang.org/x/net/html"
	"golang.org/x/net/html/atom"

	"halogenhq.dev/halogen/internal/safeurl"
)

// tags are the elements that the editor writes, which is all that its HTML
// keeps.
var tags = []string{
	"p", "br", "h1", "h2", "h3", "h4", "h5", "h6", "strong", "em", "u", "s", "sub", "sup", "code", "mark",
	"small", "span", "pre", "blockquote", "ul", "ol", "li", "a", "img", "hr", "div", "details", "summary",
	"table", "colgroup", "col", "thead", "tbody", "tr", "th", "td",
}

// rel is the rel of every link, which opens it without access to the page.
const rel = "noopener noreferrer nofollow"

// nodeAttributes are the attributes of a custom block's div, and of a
// mention's or a merge tag's span.
var nodeAttributes = []string{"data-id", "data-config", "data-label"}

// policyOf returns the allow-list of the editor's HTML: its elements, their
// attributes, the styles of a block's alignment, a text color and a
// table's column widths, and links and images whose URLs are relative or
// have one of the panel's schemes or the rules' own. A div keeps only the
// lead class and the data-types of a section's content, a grid and its
// columns, a grid at most 12 columns, and a span only the data-color of the
// rules' text colors. A script or a style goes with its content. A div and a
// span keep the data-types of the custom blocks, mentions and merge tags
// only where the rules declare them, and their data-id, data-config and
// data-label, which settle then checks.
func (r *Rules) policyOf() *bluemonday.Policy {
	r.once.Do(func() {
		p := bluemonday.NewPolicy()
		p.AllowElements(tags...)
		p.AllowNoAttrs().OnElements("a", "img", "span", "div", "th", "td", "table", "col")
		p.AllowAttrs("href").OnElements("a")
		p.AllowAttrs("target").Matching(regexp.MustCompile(`^_blank$`)).OnElements("a")
		p.AllowAttrs("src", "alt", "title", "data-id", "width", "height").OnElements("img")
		p.AllowAttrs("start").OnElements("ol")
		p.AllowAttrs("colspan", "rowspan", "colwidth").OnElements("th", "td")
		p.AllowStyles("text-align", "color", "width", "min-width").MatchingHandler(isPlainStyle).
			OnElements("p", "h1", "h2", "h3", "h4", "h5", "h6", "span", "table", "col")
		p.AllowAttrs("class").Matching(regexp.MustCompile(`(^|\s)lead(\s|$)`)).OnElements("div")
		divTypes := []string{"detailsContent", "grid", "gridColumn"}
		if len(r.Blocks) > 0 {
			divTypes = append(divTypes, "customBlock")
		}
		p.AllowAttrs("data-type").Matching(oneOf(divTypes)).OnElements("div")
		p.AllowAttrs("data-cols").Matching(regexp.MustCompile(`^([1-9]|1[0-2])$`)).OnElements("div")
		var spanTypes []string
		if r.Mentions {
			spanTypes = append(spanTypes, "mention")
			p.AllowAttrs("data-mention-suggestion-char").Matching(regexp.MustCompile(`^@$`)).OnElements("span")
		}
		if r.EveryMergeTag || len(r.MergeTags) > 0 {
			spanTypes = append(spanTypes, "mergeTag")
		}
		if len(spanTypes) > 0 {
			p.AllowAttrs("data-type").Matching(oneOf(spanTypes)).OnElements("span")
		}
		if len(r.Colors) > 0 {
			p.AllowAttrs("data-color").Matching(oneOf(r.Colors)).OnElements("span")
		}
		p.AllowAttrs(nodeAttributes...).OnElements("div", "span")
		for _, plugin := range r.Plugins {
			for element, attributes := range plugin.Elements {
				p.AllowElements(element)
				if len(attributes) > 0 {
					p.AllowAttrs(attributes...).OnElements(element)
				}
			}
		}
		p.AllowURLSchemes(slices.Concat(safeurl.Schemes, r.Schemes)...)
		p.AllowRelativeURLs(true)
		p.RequireParseableURLs(true)
		r.policy = p
	})

	return r.policy
}

// isPlainStyle reports whether a style's value loads or runs nothing.
func isPlainStyle(value string) bool {
	lower := strings.ToLower(value)

	return !strings.Contains(lower, "url(") && !strings.Contains(lower, "expression") && !strings.ContainsAny(value, `\<>`)
}

func oneOf(values []string) *regexp.Regexp {
	quoted := make([]string, len(values))
	for i, value := range values {
		quoted[i] = regexp.QuoteMeta(value)
	}

	return regexp.MustCompile(`^(` + strings.Join(quoted, "|") + `)$`)
}

// SanitizeHTML returns what the rules keep of content, HTML that an editor
// wrote or a request sent: the allow-list's elements and attributes, each
// link with its rel, and the custom blocks, mentions and merge tags that the
// rules declare. A block stays when its type is declared and its config
// decodes into it, with the config as the block writes it, and goes with
// whatever it holds otherwise; a mention or a merge tag that the rules
// don't declare becomes plain text. Nil rules are the editor's defaults,
// which declare none.
func SanitizeHTML(content string, rules *Rules) string {
	if rules == nil {
		rules = defaultRules
	}

	return settle(rules.policyOf().Sanitize(content), rules)
}

// defaultRules are the editor's default rules.
var defaultRules = &Rules{}

// IsBlankHTML reports whether content shows nothing: no text but spaces, no
// image, no rule and no custom block.
func IsBlankHTML(content string) bool {
	tokens := html.NewTokenizer(strings.NewReader(content))
	for {
		switch tokens.Next() {
		case html.ErrorToken:
			return true
		case html.TextToken:
			if strings.TrimSpace(strings.ReplaceAll(string(tokens.Text()), " ", " ")) != "" {
				return false
			}
		case html.StartTagToken, html.SelfClosingTagToken:
			token := tokens.Token()
			if token.DataAtom == atom.Img || token.DataAtom == atom.Hr || attribute(token, "data-type") == "customBlock" {
				return false
			}
		}
	}
}

// settle checks the custom blocks, mentions and merge tags of content, HTML
// that the policy kept, and writes it as the editor's serializer does: void
// elements without a slash, and text and attributes escaped alone.
func settle(content string, rules *Rules) string {
	var settled strings.Builder
	tokens := html.NewTokenizer(strings.NewReader(content))
	// How deep the reader is in a dropped block.
	dropped := 0
	for {
		kind := tokens.Next()
		if kind == html.ErrorToken {
			return settled.String()
		}
		token := tokens.Token()
		if dropped > 0 {
			switch {
			case kind == html.EndTagToken && token.DataAtom == atom.Div:
				dropped--
			case kind == html.StartTagToken && token.DataAtom == atom.Div:
				dropped++
			}
			continue
		}
		switch kind {
		case html.TextToken:
			settled.WriteString(escapeText(token.Data))
		case html.EndTagToken:
			settled.WriteString("</" + token.Data + ">")
		case html.StartTagToken, html.SelfClosingTagToken:
			switch token.DataAtom {
			case atom.Div, atom.Span:
				if !settleNode(&token, rules) {
					dropped = 1
					if kind == html.SelfClosingTagToken {
						dropped = 0
					}
					continue
				}
			case atom.A:
				token.Attr = slices.DeleteFunc(token.Attr, func(a html.Attribute) bool { return a.Key == "rel" })
				token.Attr = append(token.Attr, html.Attribute{Key: "rel", Val: rel})
			}
			for i, a := range token.Attr {
				switch a.Key {
				case "style":
					token.Attr[i].Val = compactStyle(a.Val)
				case "class":
					// The policy keeps a class that holds lead among others.
					token.Attr[i].Val = "lead"
				}
			}
			settled.WriteString(OpeningTag(token.Data, token.Attr))
			if kind == html.SelfClosingTagToken && !isVoid(token.DataAtom) {
				settled.WriteString("</" + token.Data + ">")
			}
		}
	}
}

// settleNode settles the node attributes of a div or a span, and reports
// whether the element stays.
func settleNode(token *html.Token, rules *Rules) bool {
	take := func(key string) (string, bool) {
		for i, a := range token.Attr {
			if a.Key == key {
				token.Attr = slices.Delete(token.Attr, i, i+1)
				return a.Val, true
			}
		}
		return "", false
	}
	kind, typed := take("data-type")
	id, hasID := take("data-id")
	config, hasConfig := take("data-config")
	label, hasLabel := take("data-label")
	var node []html.Attribute
	switch {
	case token.DataAtom == atom.Div && kind == "customBlock":
		block, ok := rules.Block(id)
		if !hasID || !hasConfig || !ok {
			return false
		}
		written, ok := block.Config(jsontext.Value(config))
		if !ok {
			return false
		}
		node = []html.Attribute{{Key: "data-id", Val: id}, {Key: "data-config", Val: string(written)}}
	case token.DataAtom == atom.Div && !typed && hasConfig:
		return false
	case token.DataAtom == atom.Span && kind == "mention":
		if hasID && hasLabel {
			node = []html.Attribute{{Key: "data-id", Val: id}, {Key: "data-label", Val: label}}
		} else {
			take("data-mention-suggestion-char")
		}
	case token.DataAtom == atom.Span && kind == "mergeTag":
		if hasID && rules.isMergeTag(id) {
			node = []html.Attribute{{Key: "data-id", Val: id}}
		}
	}
	if typed && (len(node) > 0 || kind != "mention" && kind != "mergeTag") {
		node = append([]html.Attribute{{Key: "data-type", Val: kind}}, node...)
	}
	token.Attr = append(node, token.Attr...)

	return true
}

// compactStyle writes the declarations of style as the editor's serializer
// does, "text-align:center;color:red".
func compactStyle(style string) string {
	var declarations []string
	for declaration := range strings.SplitSeq(style, ";") {
		name, value, ok := strings.Cut(declaration, ":")
		if ok {
			declarations = append(declarations, strings.TrimSpace(name)+":"+strings.TrimSpace(value))
		}
	}

	return strings.Join(declarations, ";")
}

func attribute(token html.Token, key string) string {
	for _, a := range token.Attr {
		if a.Key == key {
			return a.Val
		}
	}

	return ""
}

func isVoid(element atom.Atom) bool {
	return element == atom.Br || element == atom.Img || element == atom.Hr || element == atom.Col
}

// OpeningTag returns the opening tag of the element name with attributes,
// each value escaped.
func OpeningTag(name string, attributes []html.Attribute) string {
	var tag strings.Builder
	tag.WriteString("<" + name)
	for _, a := range attributes {
		tag.WriteString(" " + a.Key + `="` + escapeAttribute(a.Val) + `"`)
	}
	tag.WriteString(">")

	return tag.String()
}

var (
	textEscaper      = strings.NewReplacer("&", "&amp;", " ", "&nbsp;", "<", "&lt;", ">", "&gt;")
	attributeEscaper = strings.NewReplacer("&", "&amp;", " ", "&nbsp;", `"`, "&quot;")
)

// escapeText escapes text as HTML's serializer does: &, a non-breaking
// space, < and >.
func escapeText(text string) string {
	return textEscaper.Replace(text)
}

func escapeAttribute(value string) string {
	return attributeEscaper.Replace(value)
}
