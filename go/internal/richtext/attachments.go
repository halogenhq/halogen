package richtext

import (
	"regexp"
	"slices"
	"strings"

	"github.com/yuin/goldmark"
	"github.com/yuin/goldmark/ast"
	"github.com/yuin/goldmark/extension"
	"github.com/yuin/goldmark/text"
	"golang.org/x/net/html"
	"golang.org/x/net/html/atom"
)

// Format is how an editor's column holds its content, and so where the
// content holds its attached images.
type Format int

// The formats of an editor's content.
const (
	// FormatHTML is a rich editor's HTML, whose images hold their file in
	// their data-id.
	FormatHTML Format = iota
	// FormatDocument is a rich editor's TipTap JSON document, whose image
	// nodes hold their file in their id.
	FormatDocument
	// FormatMarkdown is a Markdown editor's text, whose images hold an
	// upload's token, or a stored file's URL, as their destination.
	FormatMarkdown
)

// Resolve gives the file that an attachment's id, an upload's token or a
// stored file's path, stands for once a save settles it: its path, and its
// URL, or "" for a private file, whose URL expires. It reports false for an
// id that the save doesn't approve.
type Resolve func(id string) (path, url string, ok bool)

// Attachments returns the paths and tokens of the images attached in
// content, as format holds it, decoded from JSON: the data-id of each image
// of HTML, the id of each image node of a document, or each Markdown image
// whose destination is an upload's token or the URL of a file on the disk
// whose URLs start with base.
func Attachments(format Format, content any, base string) []string {
	switch content := content.(type) {
	case string:
		switch format {
		case FormatHTML:
			var ids []string
			eachImage(content, func(token *html.Token) {
				if id, ok := takeAttribute(token, "data-id"); ok {
					ids = append(ids, id)
				}
			})
			return ids
		case FormatMarkdown:
			var ids []string
			for _, destination := range markdownImages(content) {
				if id, ok := markdownAttachment(destination, base); ok {
					ids = append(ids, id)
				}
			}
			return ids
		}
	case map[string]any:
		if format == FormatDocument {
			var ids []string
			eachImageNode(content, 0, func(attrs map[string]any) {
				if id, ok := attrs["id"].(string); ok {
					ids = append(ids, id)
				}
			})
			return ids
		}
	}

	return nil
}

// Attach returns content with each of its attachments as resolve settles
// it. An HTML image takes the path in its data-id and the URL in its src,
// or loses its src for a private file, and an image whose data-id resolve
// doesn't approve loses its data-id; the HTML is then sanitized by rules
// again, so that it holds no file that the save didn't approve. A document's
// image node takes the path in its id the same way. A Markdown image takes
// the file's URL as its destination.
func Attach(format Format, content any, rules *Rules, base string, resolve Resolve) any {
	switch content := content.(type) {
	case string:
		switch format {
		case FormatHTML:
			return attachHTML(content, rules, resolve)
		case FormatMarkdown:
			for _, destination := range markdownImages(content) {
				id, ok := markdownAttachment(destination, base)
				if !ok {
					continue
				}
				if _, url, ok := resolve(id); ok && url != "" && url != destination {
					content = strings.ReplaceAll(content, destination, url)
				}
			}
			return content
		}
	case map[string]any:
		if format == FormatDocument {
			eachImageNode(content, 0, func(attrs map[string]any) {
				id, ok := attrs["id"].(string)
				if !ok {
					return
				}
				delete(attrs, "id")
				path, url, ok := resolve(id)
				if !ok {
					return
				}
				if url != "" {
					attrs["src"] = url
				} else {
					delete(attrs, "src")
				}
				attrs["id"] = path
			})
		}
	}

	return content
}

// Detach returns content without its attached images, which Attachments
// lists, each with the figure around it and its caption. The images that
// hold no file stay.
func Detach(format Format, content any, base string) any {
	switch content := content.(type) {
	case string:
		switch format {
		case FormatHTML:
			return detachHTML(content)
		case FormatMarkdown:
			for _, destination := range markdownImages(content) {
				if _, ok := markdownAttachment(destination, base); ok {
					image := regexp.MustCompile(`!\[[^\]]*\]\(\s*<?` + regexp.QuoteMeta(destination) + `[^)]*\)`)
					content = image.ReplaceAllString(content, "")
				}
			}
			return content
		}
	case map[string]any:
		if format == FormatDocument {
			detachNodes(content, 0)
		}
	}

	return content
}

func detachHTML(content string) string {
	var kept []string
	// Where each open figure starts in kept.
	var figures []int
	// How deep the reader is in a dropped figure.
	dropped := 0
	tokens := html.NewTokenizer(strings.NewReader(content))
	for {
		kind := tokens.Next()
		if kind == html.ErrorToken {
			return strings.Join(kept, "")
		}
		raw := string(tokens.Raw())
		token := tokens.Token()
		opens := kind == html.StartTagToken && token.DataAtom == atom.Figure
		closes := kind == html.EndTagToken && token.DataAtom == atom.Figure
		if dropped > 0 {
			if opens {
				dropped++
			} else if closes {
				dropped--
			}
			continue
		}
		last := len(figures) - 1
		switch {
		case token.DataAtom == atom.Img && Attribute(token, "data-id") != "":
			if last >= 0 {
				kept, figures, dropped = kept[:figures[last]], figures[:last], 1
			}
			continue
		case opens:
			figures = append(figures, len(kept))
		case closes && last >= 0:
			figures = figures[:last]
		}
		kept = append(kept, raw)
	}
}

func detachNodes(node map[string]any, depth int) {
	children, ok := node["content"].([]any)
	if !ok || depth > maxDepth {
		return
	}
	node["content"] = slices.DeleteFunc(children, func(held any) bool {
		child, ok := held.(map[string]any)
		if !ok {
			return false
		}
		if isAttached(child) {
			return true
		}
		if held, _ := child["content"].([]any); child["type"] == "figure" && slices.ContainsFunc(held, isAttached) {
			return true
		}
		detachNodes(child, depth+1)
		return false
	})
}

func isAttached(node any) bool {
	image, _ := node.(map[string]any)
	attrs, _ := image["attrs"].(map[string]any)
	_, attached := attrs["id"].(string)

	return attached && image["type"] == "image"
}

func attachHTML(content string, rules *Rules, resolve Resolve) string {
	approved := map[string]bool{}
	rewritten := rewriteImages(content, func(token *html.Token) {
		id, ok := takeAttribute(token, "data-id")
		if !ok {
			return
		}
		path, url, ok := resolve(id)
		if !ok {
			return
		}
		takeAttribute(token, "src")
		if url != "" {
			token.Attr = append(token.Attr, html.Attribute{Key: "src", Val: url})
		}
		approved[path] = true
		token.Attr = append(token.Attr, html.Attribute{Key: "data-id", Val: path})
	})

	return rewriteImages(SanitizeHTML(rewritten, rules), func(token *html.Token) {
		if id, ok := takeAttribute(token, "data-id"); ok && approved[id] {
			token.Attr = append(token.Attr, html.Attribute{Key: "data-id", Val: id})
		}
	})
}

// ShowAttachments returns content, HTML, with the src of each attached image
// set to what url gives for its file's path, which its data-id holds.
func ShowAttachments(content string, url func(path string) (string, error)) (string, error) {
	return showAttachments(content, url, func(*html.Token) bool { return true })
}

// ShowMissingAttachments does what ShowAttachments does for the images that
// have no src, as a private disk's.
func ShowMissingAttachments(content string, url func(path string) (string, error)) (string, error) {
	return showAttachments(content, url, func(image *html.Token) bool { return Attribute(*image, "src") == "" })
}

// WithoutAttachments returns content, HTML, without the path of each attached
// image's file.
func WithoutAttachments(content string) string {
	return rewriteImages(content, func(token *html.Token) { takeAttribute(token, "data-id") })
}

func showAttachments(content string, url func(path string) (string, error), shows func(image *html.Token) bool) (string, error) {
	urls := map[string]string{}
	var failed error
	shown := rewriteImages(content, func(token *html.Token) {
		path := Attribute(*token, "data-id")
		if failed != nil || path == "" || !shows(token) {
			return
		}
		if _, ok := urls[path]; !ok {
			if urls[path], failed = url(path); failed != nil {
				return
			}
		}
		takeAttribute(token, "src")
		token.Attr = append(token.Attr, html.Attribute{Key: "src", Val: urls[path]})
	})
	if failed != nil {
		return "", failed
	}

	return shown, nil
}

func eachImage(content string, visit func(token *html.Token)) {
	rewriteImages(content, visit)
}

func rewriteImages(content string, change func(token *html.Token)) string {
	var rewritten strings.Builder
	tokens := html.NewTokenizer(strings.NewReader(content))
	for {
		kind := tokens.Next()
		if kind == html.ErrorToken {
			return rewritten.String()
		}
		raw := string(tokens.Raw())
		if kind != html.StartTagToken && kind != html.SelfClosingTagToken {
			rewritten.WriteString(raw)
			continue
		}
		token := tokens.Token()
		if token.DataAtom != atom.Img {
			rewritten.WriteString(raw)
			continue
		}
		change(&token)
		rewritten.WriteString(OpeningTag(token.Data, token.Attr))
	}
}

func takeAttribute(token *html.Token, key string) (string, bool) {
	for i, a := range token.Attr {
		if a.Key == key {
			token.Attr = append(token.Attr[:i:i], token.Attr[i+1:]...)
			return a.Val, true
		}
	}

	return "", false
}

func eachImageNode(node map[string]any, depth int, visit func(attrs map[string]any)) {
	if depth > maxDepth {
		return
	}
	if kind, _ := node["type"].(string); kind == "image" {
		if attrs, ok := node["attrs"].(map[string]any); ok {
			visit(attrs)
		}
	}
	children, _ := node["content"].([]any)
	for _, child := range children {
		if child, ok := child.(map[string]any); ok {
			eachImageNode(child, depth+1, visit)
		}
	}
}

// A Markdown editor's preview renders it as GitHub does.
var markdown = goldmark.New(goldmark.WithExtensions(extension.GFM))

func markdownImages(content string) []string {
	source := []byte(content)
	var destinations []string
	_ = ast.Walk(markdown.Parser().Parse(text.NewReader(source)), func(node ast.Node, entering bool) (ast.WalkStatus, error) {
		if image, ok := node.(*ast.Image); ok && entering {
			destinations = append(destinations, string(image.Destination))
		}
		return ast.WalkContinue, nil
	})

	return destinations
}

func markdownAttachment(destination, base string) (string, bool) {
	if isToken(destination) {
		return destination, true
	}
	path, found := strings.CutPrefix(destination, base)
	if !found || base == "" || path == "" {
		return "", false
	}

	return path, true
}

// A token is an encrypted payload in standard base64, which no image's URL or file name is.
func isToken(destination string) bool {
	if len(destination) < 64 {
		return false
	}
	return strings.Trim(destination, "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=") == ""
}
