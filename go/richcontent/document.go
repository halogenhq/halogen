package richcontent

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"
	"strconv"
	"strings"
)

// maxDepth is how deep a JSON document's nodes may nest, as Filament's
// limit: deeper nodes are dropped.
const maxDepth = 100

// maxGridColumns is the most columns a grid takes.
const maxGridColumns = 12

// blocks are the nodes of TipTap's JSON document that the editor writes
// without attributes, beside those whose attributes the sanitizer checks.
var blocks = []string{
	"doc", "blockquote", "bulletList", "listItem", "codeBlock", "horizontalRule", "lead", "details",
	"detailsSummary", "detailsContent", "tableRow", "gridColumn",
}

// marks are the marks that the editor writes without attributes.
var marks = []string{"bold", "italic", "underline", "strike", "code", "subscript", "superscript", "highlight", "small"}

var alignments = []string{"start", "center", "end", "justify"}

// SanitizeDocument returns what the rules keep of document, a TipTap JSON
// document: its nodes, marks and attributes that the editor writes, with
// links and images whose URLs are safe, and no node deeper than 100. A
// value that isn't a document is an empty one.
func SanitizeDocument(document map[string]any, rules *Rules) map[string]any {
	if kind, _ := document["type"].(string); kind == "doc" {
		if clean := sanitizeNode(document, 0, rules); clean != nil {
			return clean
		}
	}

	return map[string]any{"type": "doc", "content": []any{}}
}

func sanitizeNode(node map[string]any, depth int, rules *Rules) map[string]any {
	if depth > maxDepth {
		return nil
	}
	kind, ok := node["type"].(string)
	if !ok {
		return nil
	}
	given, _ := node["attrs"].(map[string]any)
	count := func(name string, most float64) (float64, bool) {
		value, ok := given[name].(float64)
		return value, ok && value >= 1 && value <= most && value == float64(int64(value))
	}
	attrs := map[string]any{}
	clean := map[string]any{"type": kind}
	switch kind {
	case "paragraph", "heading":
		if align, ok := given["textAlign"].(string); ok && slices.Contains(alignments, align) {
			attrs["textAlign"] = align
		}
		if level, ok := count("level", 6); ok && kind == "heading" {
			attrs["level"] = level
		}
	case "orderedList":
		if start, ok := given["start"].(float64); ok && start >= 0 && start == float64(int64(start)) {
			attrs["start"] = start
		}
	case "text":
		text, _ := node["text"].(string)
		if text == "" {
			return nil
		}
		clean["text"] = text
		var kept []any
		list, _ := node["marks"].([]any)
		for _, mark := range list {
			if mark, ok := mark.(map[string]any); ok {
				if mark := sanitizeMark(mark, rules); mark != nil {
					kept = append(kept, mark)
				}
			}
		}
		if len(kept) > 0 {
			clean["marks"] = kept
		}
	case "image":
		for _, name := range []string{"alt", "title", "id"} {
			if text, ok := given[name].(string); ok {
				attrs[name] = text
			}
		}
		for _, name := range []string{"width", "height"} {
			if size, ok := given[name].(float64); ok && size >= 0 && size == float64(int64(size)) {
				attrs[name] = size
			}
		}
		if src, ok := given["src"].(string); ok && (&Rules{}).isLink(src) {
			attrs["src"] = src
		}
	case "table", "hardBreak":
	case "tableCell", "tableHeader":
		for _, name := range []string{"colspan", "rowspan"} {
			if span, ok := count(name, 65535); ok {
				attrs[name] = span
			}
		}
		if widths, ok := given["colwidth"].([]any); ok && !slices.ContainsFunc(widths, func(width any) bool {
			value, ok := width.(float64)
			return !ok || value < 0 || value != float64(int64(value))
		}) {
			attrs["colwidth"] = widths
		}
	case "grid":
		if columns, ok := count("cols", maxGridColumns); ok {
			attrs["cols"] = columns
		}
	case "customBlock":
		id, _ := given["id"].(string)
		block, ok := rules.Block(id)
		if !ok {
			return nil
		}
		config, err := json.Marshal(given["config"])
		if err != nil || given["config"] == nil {
			return nil
		}
		written, ok := block.Config(jsontext.Value(config))
		if !ok {
			return nil
		}
		var value any
		if json.Unmarshal(written, &value) != nil {
			return nil
		}
		attrs["id"], attrs["config"] = id, value
	case "mention":
		if !rules.Mentions {
			return nil
		}
		switch id := given["id"].(type) {
		case string:
			attrs["id"] = id
		case float64:
			attrs["id"] = strconv.FormatFloat(id, 'f', -1, 64)
		default:
			return nil
		}
		if label, ok := given["label"].(string); ok {
			attrs["label"] = label
		}
		if given["mentionSuggestionChar"] == "@" {
			attrs["mentionSuggestionChar"] = "@"
		}
	case "mergeTag":
		id, _ := given["id"].(string)
		if id == "" || !rules.isMergeTag(id) {
			return nil
		}
		attrs["id"] = id
	default:
		if slices.Contains(blocks, kind) {
			break
		}
		allowed, ok := rules.pluginAttributes(kind, func(p Plugin) map[string][]string { return p.Nodes })
		if !ok {
			return nil
		}
		attrs = scalarAttributes(given, allowed)
	}
	if len(attrs) > 0 {
		clean["attrs"] = attrs
	}
	if content, ok := node["content"].([]any); ok {
		kept := []any{}
		for _, child := range content {
			if child, ok := child.(map[string]any); ok {
				if child := sanitizeNode(child, depth+1, rules); child != nil {
					kept = append(kept, child)
				}
			}
		}
		if len(kept) > 0 || kind == "doc" {
			clean["content"] = kept
		}
	} else if kind == "doc" {
		clean["content"] = []any{}
	}

	return clean
}

func sanitizeMark(mark map[string]any, rules *Rules) map[string]any {
	kind, _ := mark["type"].(string)
	if slices.Contains(marks, kind) {
		return map[string]any{"type": kind}
	}
	attrs, _ := mark["attrs"].(map[string]any)
	switch kind {
	case "link":
		href, ok := attrs["href"].(string)
		if !ok || !rules.isLink(href) {
			return nil
		}
		clean := map[string]any{"href": href}
		if attrs["target"] == "_blank" {
			clean["target"] = "_blank"
		}
		return map[string]any{"type": "link", "attrs": clean}
	case "textColor":
		color, ok := attrs["data-color"].(string)
		if !ok || !slices.Contains(rules.Colors, color) {
			return nil
		}
		return map[string]any{"type": "textColor", "attrs": map[string]any{"data-color": color}}
	}
	allowed, ok := rules.pluginAttributes(kind, func(p Plugin) map[string][]string { return p.Marks })
	if !ok {
		return nil
	}
	clean := map[string]any{"type": kind}
	if kept := scalarAttributes(attrs, allowed); len(kept) > 0 {
		clean["attrs"] = kept
	}

	return clean
}

// scalarAttributes returns the attributes of given that allowed names,
// whose values are strings, numbers or booleans.
func scalarAttributes(given map[string]any, allowed []string) map[string]any {
	kept := map[string]any{}
	for _, name := range allowed {
		switch value := given[name].(type) {
		case string, float64, bool:
			kept[name] = value
		}
	}

	return kept
}

// IsBlankDocument reports whether node, a document or one of its nodes,
// shows nothing: no text but spaces, no image, no rule, no custom block, no
// mention and no merge tag.
func IsBlankDocument(node map[string]any) bool {
	switch node["type"] {
	case "text":
		text, _ := node["text"].(string)
		return strings.TrimSpace(text) == ""
	case "image", "horizontalRule", "customBlock", "mention", "mergeTag":
		return false
	}
	content, _ := node["content"].([]any)
	for _, child := range content {
		if child, ok := child.(map[string]any); ok && !IsBlankDocument(child) {
			return false
		}
	}

	return true
}
