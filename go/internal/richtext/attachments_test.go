package richtext

import (
	"encoding/json/v2"
	"errors"
	"slices"
	"strings"
	"testing"
)

var token = strings.Repeat("QUJD", 20) + "=="

func TestAttachmentsAreTheImagesThatHoldAFile(t *testing.T) {
	html := `<p>a</p><img src="blob:x" data-id="` + token + `"><img src="https://cdn.test/x.png"><img data-id="posts/a.png">`
	if got := Attachments(FormatHTML, html, ""); !slices.Equal(got, []string{token, "posts/a.png"}) {
		t.Errorf("HTML: %v", got)
	}
	var document map[string]any
	_ = json.Unmarshal([]byte(`{"type":"doc","content":[{"type":"paragraph","content":[{"type":"image","attrs":{"id":"posts/a.png","src":"x"}}]},{"type":"image","attrs":{"src":"https://cdn.test/x.png"}}]}`), &document)
	if got := Attachments(FormatDocument, document, ""); !slices.Equal(got, []string{"posts/a.png"}) {
		t.Errorf("document: %v", got)
	}
	markdown := "![a](" + token + ") ![b](https://files.test/notes/b.png) ![c](https://cdn.test/c.png)\n\n```\n![d](" + strings.Repeat("Z", 64) + ")\n```"
	if got := Attachments(FormatMarkdown, markdown, "https://files.test/"); !slices.Equal(got, []string{token, "notes/b.png"}) {
		t.Errorf("Markdown: %v", got)
	}
}

func TestAttachPutsTheStoredFileInPlaceOfItsUpload(t *testing.T) {
	stored := func(url string) Resolve {
		return func(id string) (string, string, bool) {
			if id == token {
				return "posts/new.png", url, true
			}
			return "", "", false
		}
	}
	html := `<img src="blob:x" data-id="` + token + `" alt="Chart"><img src="x.png" data-id="posts/forged.png">`
	if got := Attach(FormatHTML, html, &Rules{}, "", stored("https://files.test/posts/new.png")); got != `<img alt="Chart" src="https://files.test/posts/new.png" data-id="posts/new.png"><img src="x.png">` {
		t.Errorf("public HTML: %s", got)
	}
	if got := Attach(FormatHTML, html, &Rules{}, "", stored("")); got != `<img alt="Chart" data-id="posts/new.png"><img src="x.png">` {
		t.Errorf("private HTML: %s", got)
	}
	var document map[string]any
	_ = json.Unmarshal([]byte(`{"type":"doc","content":[{"type":"image","attrs":{"id":"`+token+`","src":"blob:x"}},{"type":"image","attrs":{"id":"posts/forged.png"}}]}`), &document)
	written, _ := json.Marshal(Attach(FormatDocument, document, &Rules{}, "", stored("")), json.Deterministic(true))
	if string(written) != `{"content":[{"attrs":{"id":"posts/new.png"},"type":"image"},{"attrs":{},"type":"image"}],"type":"doc"}` {
		t.Errorf("document: %s", written)
	}
	markdown := "![Chart](" + token + ")"
	if got := Attach(FormatMarkdown, markdown, nil, "https://files.test/", stored("https://files.test/posts/new.png")); got != "![Chart](https://files.test/posts/new.png)" {
		t.Errorf("Markdown: %s", got)
	}
}

func TestDetachLeavesOutTheAttachedImagesAlone(t *testing.T) {
	html := `<p>a<img src="https://files.test/posts/a.png" data-id="posts/a.png"></p><img src="https://cdn.test/x.png">`
	if got := Detach(FormatHTML, html, ""); got != `<p>a</p><img src="https://cdn.test/x.png">` {
		t.Errorf("HTML: %s", got)
	}
	var document map[string]any
	_ = json.Unmarshal([]byte(`{"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"a"},{"type":"image","attrs":{"id":"posts/a.png"}}]},{"type":"image","attrs":{"src":"https://cdn.test/x.png"}}]}`), &document)
	left, _ := json.Marshal(Detach(FormatDocument, document, ""), json.Deterministic(true))
	if string(left) != `{"content":[{"content":[{"text":"a","type":"text"}],"type":"paragraph"},{"attrs":{"src":"https://cdn.test/x.png"},"type":"image"}],"type":"doc"}` {
		t.Errorf("document: %s", left)
	}
	markdown := `a ![A](https://files.test/notes/a.png "A") b ![c](https://cdn.test/c.png)`
	if got := Detach(FormatMarkdown, markdown, "https://files.test/"); got != "a  b ![c](https://cdn.test/c.png)" {
		t.Errorf("Markdown: %s", got)
	}
}

func TestShowAttachmentsGivesEachAttachedImageTheURLOfItsFile(t *testing.T) {
	asked := []string{}
	signed := func(path string) (string, error) {
		asked = append(asked, path)
		return "https://files.test/" + path + "?signature=1&expires=2", nil
	}

	content := `<p>a</p><img data-id="posts/a.png" alt="A"><img src="old.png" data-id="posts/a.png"><img src="https://cdn.test/x.png">`
	got, err := ShowAttachments(content, signed)
	if err != nil {
		t.Fatal(err)
	}
	src := `src="https://files.test/posts/a.png?signature=1&amp;expires=2"`
	if want := `<p>a</p><img data-id="posts/a.png" alt="A" ` + src + `><img data-id="posts/a.png" ` + src + `><img src="https://cdn.test/x.png">`; got != want {
		t.Errorf("got %s\nwant %s", got, want)
	}
	if !slices.Equal(asked, []string{"posts/a.png"}) {
		t.Errorf("the disk signs %v for one file", asked)
	}

	gone := errors.New("the disk is gone")
	if _, err := ShowAttachments(content, func(string) (string, error) { return "", gone }); !errors.Is(err, gone) {
		t.Errorf("a disk that can't sign a URL fails with %v", err)
	}
}
