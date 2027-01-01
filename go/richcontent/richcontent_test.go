package richcontent

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

type card struct{}

func (card) BlockID() string        { return "meetup-card" }
func (card) BlockLabel() i18n.Label { return i18n.LabelOf("Meetup card") }
func (card) BlockIcon() schema.Icon { return "" }

func (card) Config(config jsontext.Value) (jsontext.Value, bool) {
	var values struct {
		MeetupID int64 `json:"meetup_id"`
	}
	if json.Unmarshal(config, &values) != nil {
		return nil, false
	}
	written, err := json.Marshal(values)

	return written, err == nil
}

func (card) Render(_ context.Context, config jsontext.Value) (string, error) {
	return "<aside>" + string(config) + "</aside>", nil
}

func TestARendererReplacesBlocksAndMergeTags(t *testing.T) {
	renderer := NewRenderer().CustomBlock(card{}).MergeTagsFunc(func(name string) (string, bool) {
		return "Ann <3", name == "first_name"
	})
	got, err := renderer.HTML(context.Background(), `<p>Hi <span data-type="mergeTag" data-id="first_name">{{ First name }}</span> <span data-type="mergeTag" data-id="email">x</span></p><div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:7}"></div>`)
	if err != nil {
		t.Fatal(err)
	}
	if want := `<p>Hi Ann &lt;3 {{ email }}</p><aside>{"meetup_id":7}</aside>`; got != want {
		t.Errorf("got %s\nwant %s", got, want)
	}
	renderer.MergeTagsHTMLFunc(func(name string) (string, bool) {
		return "<strong>2 &times; Hat</strong>", name == "items"
	})
	got, err = renderer.HTML(context.Background(), `<p><span data-type="mergeTag" data-id="items">x</span> <span data-type="mergeTag" data-id="first_name">x</span> <span data-type="mergeTag" data-id="email">x</span></p>`)
	if err != nil {
		t.Fatal(err)
	}
	if want := `<p><strong>2 &times; Hat</strong> Ann &lt;3 {{ email }}</p>`; got != want {
		t.Errorf("got %s\nwant %s", got, want)
	}
	document := map[string]any{"type": "doc", "content": []any{map[string]any{"type": "paragraph", "content": []any{
		map[string]any{"type": "text", "text": "red", "marks": []any{map[string]any{"type": "textColor", "attrs": map[string]any{"data-color": "red"}}}},
	}}, map[string]any{"type": "figure", "content": []any{
		map[string]any{"type": "image", "attrs": map[string]any{"src": "/a.png", "alt": "Chairs"}},
		map[string]any{"type": "figcaption", "content": []any{map[string]any{"type": "text", "text": "The room"}}},
	}}}}
	got, err = NewRenderer().Document(context.Background(), document)
	if err != nil {
		t.Fatal(err)
	}
	if want := `<p><span data-color="red" style="color:light-dark(#dc2626, #f87171)">red</span></p><figure><img src="/a.png" alt="Chairs"><figcaption>The room</figcaption></figure>`; got != want {
		t.Errorf("got %s\nwant %s", got, want)
	}
}
