package halogen

import (
	"encoding/base64"
	"reflect"
	"testing"

	"github.com/reearth/ygo/crdt"
)

func TestADocumentsChannelNamesThePanelTheResourceTheRecordAndTheField(t *testing.T) {
	for _, c := range []struct{ path, tenant, slug, key, field, want string }{
		{"/admin", "", "posts", "42", "content", "halogen-collaboration.admin.posts.42.content"},
		{"/", "", "website/pages", "7", "body", "halogen-collaboration.root.website;pages.7.body"},
		{"/admin", "forge", "posts", "42", "content", "halogen-collaboration.admin.forge.posts.42.content"},
	} {
		if got := collaborationChannel(c.path, c.tenant, c.slug, c.key, c.field); got != c.want {
			t.Errorf("the channel is %s, not %s", got, c.want)
		}
	}
}

// fromBase64 returns text, base64, as bytes.
func fromBase64(t *testing.T, text string) []byte {
	t.Helper()
	bytes, err := base64.StdEncoding.DecodeString(text)
	if err != nil {
		t.Fatal(err)
	}

	return bytes
}

// paragraphs returns the text of each paragraph of the document state.
func paragraphs(t *testing.T, state []byte) []string {
	t.Helper()
	doc := crdt.New()
	if err := crdt.ApplyUpdateV1(doc, state, nil); err != nil {
		t.Fatal(err)
	}
	var texts []string
	for _, node := range doc.GetXmlFragment(collaborationFragment).Children() {
		if element, ok := node.(*crdt.YXmlElement); ok {
			for _, child := range element.Children() {
				if text, ok := child.(*crdt.YXmlText); ok {
					texts = append(texts, text.ToString())
				}
			}
		}
	}

	return texts
}

// The updates are those that yjs 13.6.33 writes for a "default" XML
// fragment, as the browser's TipTap sends them: a paragraph, "Begin small.",
// then " Measure first." appended to it, and the state vector after the
// first.
const (
	browserStart = "AQMBAAcBB2RlZmF1bHQDCXBhcmFncmFwaAcAAQAGBAABAQxCZWdpbiBzbWFsbC4A"
	browserEdit  = "AQEBDoQBDQ8gTWVhc3VyZSBmaXJzdC4A"
	browserSeen  = "AQEO"
)

func TestAnUpdateMergesIntoTheDraftAndABrowserFetchesWhatItLacks(t *testing.T) {
	start, edit := fromBase64(t, browserStart), fromBase64(t, browserEdit)
	draft, err := crdt.MergeUpdatesV1(start, edit)
	if err != nil {
		t.Fatal(err)
	}
	if got := paragraphs(t, draft); !reflect.DeepEqual(got, []string{"Begin small. Measure first."}) {
		t.Fatalf("the draft holds %q", got)
	}
	behind, err := crdt.EncodeStateVectorFromUpdate(start)
	if err != nil {
		t.Fatal(err)
	}
	if got := base64.StdEncoding.EncodeToString(behind); got != browserSeen {
		t.Errorf("the state vector after the start is %s, not yjs's %s", got, browserSeen)
	}
	vector, err := crdt.DecodeStateVectorV1(fromBase64(t, browserSeen))
	if err != nil {
		t.Fatal(err)
	}
	missing, err := crdt.DiffUpdateV1(draft, vector)
	if err != nil {
		t.Fatal(err)
	}
	caughtUp, err := crdt.MergeUpdatesV1(start, missing)
	if err != nil {
		t.Fatal(err)
	}
	if got := paragraphs(t, caughtUp); !reflect.DeepEqual(got, []string{"Begin small. Measure first."}) {
		t.Errorf("the browser that fetched what it lacked holds %q", got)
	}
}

func TestBytesThatArentAnUpdateAreRefused(t *testing.T) {
	if _, err := crdt.EncodeStateVectorFromUpdate([]byte("not an update")); err == nil {
		t.Error("garbage reads as an update")
	}
	if _, err := base64.StdEncoding.DecodeString("not base64!"); err == nil {
		t.Error("garbage reads as base64")
	}
}

// article returns a document as the editor writes it: a paragraph, then an
// image whose id is each of ids, the last one in a grid's column, each shown
// from a preview.
func article(t *testing.T, ids ...string) []byte {
	t.Helper()
	doc := crdt.New()
	doc.Transact(func(txn *crdt.Transaction) {
		fragment := txn.GetXmlFragment(collaborationFragment)
		paragraph := crdt.NewYXmlElement("paragraph")
		fragment.InsertElement(txn, fragment.Len(), paragraph)
		text := crdt.NewYXmlText()
		paragraph.InsertText(txn, 0, text)
		text.Insert(txn, 0, "Begin small.", nil)
		for i, id := range ids {
			parent := crdt.NewYXmlElement("paragraph")
			fragment.InsertElement(txn, fragment.Len(), parent)
			if i == len(ids)-1 && len(ids) > 1 {
				grid := crdt.NewYXmlElement("grid")
				fragment.InsertElement(txn, fragment.Len(), grid)
				parent = crdt.NewYXmlElement("gridColumn")
				grid.InsertElement(txn, 0, parent)
			}
			image := crdt.NewYXmlElement("image")
			parent.InsertElement(txn, 0, image)
			image.SetAttribute(txn, "id", id)
			image.SetAttribute(txn, "src", "blob:preview")
			image.SetAttribute(txn, "alt", "A diagram")
		}
	})

	return crdt.EncodeStateAsUpdateV1(doc, nil)
}

// imagesOf returns the id, src and alt of each image of the document state,
// "" for one it lacks.
func imagesOf(t *testing.T, state []byte) [][3]string {
	t.Helper()
	doc := crdt.New()
	if err := crdt.ApplyUpdateV1(doc, state, nil); err != nil {
		t.Fatal(err)
	}
	var found [][3]string
	doc.Transact(func(txn *crdt.Transaction) {
		for _, image := range images(txn.GetXmlFragment(collaborationFragment)) {
			var attributes [3]string
			for i, name := range []string{"id", "src", "alt"} {
				attributes[i], _ = image.GetAttribute(name)
			}
			found = append(found, attributes)
		}
	})

	return found
}

func TestASaveSettlesTheAttachmentsItStoredInTheDraft(t *testing.T) {
	state := article(t, "token-a", "attachments/kept.png", "token-b")
	attachments := map[string]attachment{
		"token-a": {path: "posts/a.png", url: "https://cdn.test/posts/a.png"},
		"token-b": {path: "posts/b.png"},
	}
	update, err := settledImages(state, attachments)
	if err != nil || update == nil {
		t.Fatalf("the draft holds the tokens, and settles with %v", err)
	}
	draft, err := crdt.MergeUpdatesV1(state, update)
	if err != nil {
		t.Fatal(err)
	}
	want := [][3]string{
		{"posts/a.png", "https://cdn.test/posts/a.png", "A diagram"},
		{"attachments/kept.png", "blob:preview", "A diagram"},
		{"posts/b.png", "", "A diagram"},
	}
	if got := imagesOf(t, draft); !reflect.DeepEqual(got, want) {
		t.Errorf("the settled draft's images are %q, not %q", got, want)
	}
	if again, err := settledImages(draft, attachments); err != nil || again != nil {
		t.Errorf("a settled draft holds a token: %v", err)
	}
}

func TestADraftWithoutTheSavesTokensIsLeftAsItIs(t *testing.T) {
	attachments := map[string]attachment{"token-a": {path: "posts/a.png"}}
	if update, err := settledImages(article(t, "attachments/kept.png"), attachments); err != nil || update != nil {
		t.Errorf("a draft without the save's tokens settles with %v", err)
	}
	if _, err := settledImages([]byte("not an update"), attachments); err == nil {
		t.Error("garbage settles")
	}
}
