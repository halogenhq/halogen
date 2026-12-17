package richcontent

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"slices"
	"strconv"
	"strings"

	"golang.org/x/net/html"
	"golang.org/x/net/html/atom"

	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/richtext"
	"halogenhq.dev/halogen/schema"
)

// Renderer renders stored rich content as the HTML that a page shows:
//
//	page, err := richcontent.NewRenderer().
//		CustomBlock(blocks.MeetupCard).
//		FileAttachmentsDisk("local").
//		HTML(ctx, *post.Content)
//
// The content is sanitized with the editor's allow-list first, whatever
// wrote it. Each custom block that the renderer declares is replaced by its
// Render, and any other dropped; each merge tag by its value from
// MergeTagsFunc, or else {{ name }}; and each image without a URL, as a
// private disk's, takes a signed URL of the attachments' disk. A mention
// shows as the editor shows it, @ and its label.
type Renderer struct {
	rules      *richtext.Rules
	colors     []*TextColor
	blocks     []Block
	extensions []Extension
	schemes    []string
	mergeTag   func(name string) (string, bool)
	storage    files.Storage
}

// NewRenderer returns a renderer that keeps the default text colors, every
// mention and every merge tag, and no custom block.
func NewRenderer() *Renderer {
	return &Renderer{colors: DefaultTextColors()}
}

// CustomBlock renders the custom blocks of block's type.
func (r *Renderer) CustomBlock(block Block) *Renderer {
	r.blocks = append(r.blocks, block)

	return r
}

// Extension keeps the elements, nodes and marks of extension, as the editor
// that wrote the content does.
func (r *Renderer) Extension(extension Extension) *Renderer {
	r.extensions = append(r.extensions, extension)

	return r
}

// TextColors keeps colors, as the editor that wrote the content offers
// them, in place of the defaults.
func (r *Renderer) TextColors(colors ...*TextColor) *Renderer {
	r.colors = colors

	return r
}

// LinkProtocols keeps links with the URL schemes protocols, as the editor's
// LinkProtocols does.
func (r *Renderer) LinkProtocols(protocols ...string) *Renderer {
	r.schemes = protocols

	return r
}

// MergeTagsFunc replaces each merge tag with what value returns for its
// name, which the HTML escapes. A tag that value doesn't know shows as
// {{ name }}.
func (r *Renderer) MergeTagsFunc(value func(name string) (string, bool)) *Renderer {
	r.mergeTag = value

	return r
}

// FileAttachmentsDisk gives each image without a URL a URL of the disk named
// disk, which holds the attachments, as the editor's FileAttachmentsDisk. It
// is the default disk unless it is set.
func (r *Renderer) FileAttachmentsDisk(disk string) *Renderer {
	r.storage.Disk = disk

	return r
}

// FileAttachmentsVisibility sets whether the attachments' URLs are public or
// signed for 30 minutes, as the editor's FileAttachmentsVisibility.
func (r *Renderer) FileAttachmentsVisibility(visibility schema.FileVisibility) *Renderer {
	r.storage.Visibility = visibility

	return r
}

func (r *Renderer) rulesOf() *richtext.Rules {
	if r.rules == nil {
		names := make([]string, len(r.colors))
		for i, color := range r.colors {
			names[i] = color.name
		}
		r.rules = &richtext.Rules{Colors: names, Schemes: r.schemes, Mentions: true, EveryMergeTag: true}
		for _, block := range r.blocks {
			r.rules.Blocks = append(r.rules.Blocks, block)
		}
		for _, extension := range r.extensions {
			r.rules.Extensions = append(r.rules.Extensions, richtext.Extension(extension))
		}
	}

	return r.rules
}

// HTML renders content, stored HTML.
func (r *Renderer) HTML(ctx context.Context, content string) (string, error) {
	rendered, err := r.replaceNodes(ctx, richtext.SanitizeHTML(content, r.rulesOf()))
	if err != nil {
		return "", err
	}

	return richtext.ShowMissingAttachments(rendered, func(path string) (string, error) { return r.storage.URL(ctx, path) })
}

// Document renders document, a stored TipTap JSON document, as the HTML
// that the editor writes for it.
func (r *Renderer) Document(ctx context.Context, document map[string]any) (string, error) {
	var written strings.Builder
	writeNode(document, r.colors, &written)

	return r.HTML(ctx, written.String())
}

func (r *Renderer) replaceNodes(ctx context.Context, content string) (string, error) {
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
		switch richtext.Attribute(token, "data-type") {
		case "customBlock":
			id := richtext.Attribute(token, "data-id")
			if i := slices.IndexFunc(r.blocks, func(block Block) bool { return block.BlockID() == id }); i >= 0 {
				html, err := r.blocks[i].Render(ctx, jsontext.Value(richtext.Attribute(token, "data-config")))
				if err != nil {
					return "", fmt.Errorf("the %s block: %w", id, err)
				}
				rendered.WriteString(html)
			}
			skipping, depth = atom.Div, 1
		case "mergeTag":
			name := richtext.Attribute(token, "data-id")
			value, ok := "", false
			if r.mergeTag != nil {
				value, ok = r.mergeTag(name)
			}
			if !ok {
				value = "{{ " + name + " }}"
			}
			rendered.WriteString(richtext.EscapeText(value))
			skipping, depth = atom.Span, 1
		default:
			rendered.WriteString(raw)
		}
	}
}

// As the editor's getHTML writes it; a node that the editor doesn't write keeps only its content.
func writeNode(node map[string]any, colors []*TextColor, out *strings.Builder) {
	attrs, _ := node["attrs"].(map[string]any)
	text := func(name string) (string, bool) {
		value, ok := attrs[name].(string)
		return value, ok
	}
	number := func(name string) (string, bool) {
		value, ok := attrs[name].(float64)
		return strconv.FormatFloat(value, 'f', -1, 64), ok && value >= 0
	}
	align := func() []html.Attribute {
		if align, ok := text("textAlign"); ok {
			return []html.Attribute{{Key: "style", Val: "text-align: " + align}}
		}
		return nil
	}
	wrap := func(name string, attributes []html.Attribute) {
		out.WriteString(richtext.OpeningTag(name, attributes))
		writeChildren(node, colors, out)
		out.WriteString("</" + name + ">")
	}
	kind, _ := node["type"].(string)
	switch kind {
	case "text":
		writeText(node, colors, out)
	case "paragraph":
		wrap("p", align())
	case "heading":
		level, ok := attrs["level"].(float64)
		if !ok || level < 1 || level > 6 {
			level = 1
		}
		wrap("h"+strconv.Itoa(int(level)), align())
	case "blockquote":
		wrap("blockquote", nil)
	case "bulletList":
		wrap("ul", nil)
	case "orderedList":
		var attributes []html.Attribute
		if start, ok := number("start"); ok && start != "1" {
			attributes = []html.Attribute{{Key: "start", Val: start}}
		}
		wrap("ol", attributes)
	case "listItem":
		wrap("li", nil)
	case "codeBlock":
		out.WriteString("<pre><code>")
		writeChildren(node, colors, out)
		out.WriteString("</code></pre>")
	case "horizontalRule":
		out.WriteString("<hr>")
	case "hardBreak":
		out.WriteString("<br>")
	case "image":
		var attributes []html.Attribute
		for _, key := range [][2]string{{"src", "src"}, {"alt", "alt"}, {"title", "title"}, {"id", "data-id"}} {
			if value, ok := text(key[0]); ok {
				attributes = append(attributes, html.Attribute{Key: key[1], Val: value})
			}
		}
		for _, name := range []string{"width", "height"} {
			if value, ok := number(name); ok {
				attributes = append(attributes, html.Attribute{Key: name, Val: value})
			}
		}
		out.WriteString(richtext.OpeningTag("img", attributes))
	case "lead":
		wrap("div", []html.Attribute{{Key: "class", Val: "lead"}})
	case "details":
		wrap("details", nil)
	case "detailsSummary":
		wrap("summary", nil)
	case "detailsContent":
		wrap("div", []html.Attribute{{Key: "data-type", Val: "detailsContent"}})
	case "table":
		out.WriteString("<table><tbody>")
		writeChildren(node, colors, out)
		out.WriteString("</tbody></table>")
	case "tableRow":
		wrap("tr", nil)
	case "tableCell", "tableHeader":
		var attributes []html.Attribute
		for _, name := range []string{"colspan", "rowspan"} {
			if value, ok := number(name); ok {
				attributes = append(attributes, html.Attribute{Key: name, Val: value})
			}
		}
		wrap(map[string]string{"tableCell": "td", "tableHeader": "th"}[kind], attributes)
	case "grid":
		columns, ok := number("cols")
		if !ok {
			columns = "2"
		}
		wrap("div", []html.Attribute{{Key: "data-type", Val: "grid"}, {Key: "data-cols", Val: columns}})
	case "gridColumn":
		wrap("div", []html.Attribute{{Key: "data-type", Val: "gridColumn"}})
	case "customBlock":
		id, _ := text("id")
		config, _ := json.Marshal(attrs["config"])
		out.WriteString(richtext.OpeningTag("div", []html.Attribute{{Key: "data-type", Val: "customBlock"}, {Key: "data-id", Val: id}, {Key: "data-config", Val: string(config)}}))
		out.WriteString("</div>")
	case "mention":
		label, _ := text("label")
		id, ok := text("id")
		if !ok {
			id, _ = number("id")
		}
		out.WriteString(richtext.OpeningTag("span", []html.Attribute{
			{Key: "data-type", Val: "mention"}, {Key: "data-id", Val: id}, {Key: "data-label", Val: label},
			{Key: "data-mention-suggestion-char", Val: "@"},
		}))
		out.WriteString(richtext.EscapeText("@" + label))
		out.WriteString("</span>")
	case "mergeTag":
		id, _ := text("id")
		out.WriteString(richtext.OpeningTag("span", []html.Attribute{{Key: "data-type", Val: "mergeTag"}, {Key: "data-id", Val: id}}))
		out.WriteString(richtext.EscapeText("{{ " + id + " }}"))
		out.WriteString("</span>")
	default:
		writeChildren(node, colors, out)
	}
}

func writeChildren(node map[string]any, colors []*TextColor, out *strings.Builder) {
	content, _ := node["content"].([]any)
	for _, child := range content {
		if child, ok := child.(map[string]any); ok {
			writeNode(child, colors, out)
		}
	}
}

// The first mark is the outermost.
func writeText(node map[string]any, colors []*TextColor, out *strings.Builder) {
	type element struct {
		name       string
		attributes []html.Attribute
	}
	var elements []element
	list, _ := node["marks"].([]any)
	for _, mark := range list {
		mark, _ := mark.(map[string]any)
		attrs, _ := mark["attrs"].(map[string]any)
		simple := map[string]string{
			"bold": "strong", "italic": "em", "underline": "u", "strike": "s", "code": "code",
			"subscript": "sub", "superscript": "sup", "highlight": "mark", "small": "small",
		}
		switch kind, _ := mark["type"].(string); kind {
		case "link":
			href, ok := attrs["href"].(string)
			if !ok {
				continue
			}
			attributes := []html.Attribute{{Key: "href", Val: href}}
			if target, ok := attrs["target"].(string); ok {
				attributes = append(attributes, html.Attribute{Key: "target", Val: target})
			}
			elements = append(elements, element{"a", attributes})
		case "textColor":
			name, _ := attrs["data-color"].(string)
			index := slices.IndexFunc(colors, func(color *TextColor) bool { return color.name == name })
			if index < 0 {
				continue
			}
			elements = append(elements, element{"span", []html.Attribute{{Key: "data-color", Val: name}, {Key: "style", Val: "color: " + colors[index].css()}}})
		default:
			if name, ok := simple[kind]; ok {
				elements = append(elements, element{name: name})
			}
		}
	}
	for _, e := range elements {
		out.WriteString(richtext.OpeningTag(e.name, e.attributes))
	}
	text, _ := node["text"].(string)
	out.WriteString(richtext.EscapeText(text))
	for i := len(elements) - 1; i >= 0; i-- {
		out.WriteString("</" + elements[i].name + ">")
	}
}
