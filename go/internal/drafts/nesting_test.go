package drafts

import (
	"bytes"
	"context"
	"slices"
	"strings"
	"testing"

	"github.com/reearth/ygo/crdt"
	"github.com/reearth/ygo/encoding"

	"halogenhq.dev/halogen/collaboration"
)

// One item under the root "default", whose value is depth values, each the
// only item of the one before.
func nestedValue(depth int) []byte {
	update := slices.Concat([]byte{1, 1, 7, 0, 8, 1, 7}, []byte("default"), []byte{1})
	update = append(update, bytes.Repeat([]byte{117, 1}, depth-1)...)

	return append(update, 126, 0)
}

// depth elements of the client 7, from the clock from, each the child of the
// one before, then the blocks that beside holds.
func nestedElements(from, depth int, beside ...[]byte) []byte {
	return encoding.EncodeBytes(func(e *encoding.Encoder) {
		e.WriteVarUint(1)
		e.WriteVarUint(uint64(depth + len(beside)))
		e.WriteVarUint(7)
		e.WriteVarUint(uint64(from))
		for clock := from; clock < from+depth; clock++ {
			e.WriteUint8(7)
			if clock == 0 {
				e.WriteVarUint(1)
				e.WriteVarString("default")
			} else {
				e.WriteVarUint(0)
				e.WriteVarUint(7)
				e.WriteVarUint(uint64(clock - 1))
			}
			e.WriteUint8(3)
			e.WriteVarString("p")
		}
		for _, block := range beside {
			e.WriteRaw(block)
		}
		e.WriteVarUint(0)
	})
}

func TestADocumentNestsAsDeepAsAnEditors(t *testing.T) {
	// An empty text beside the hundredth element, a text in that text, and an attribute of the hundredth element.
	text, inText := []byte{0x87, 7, 99, 6}, []byte{7, 0, 7, 100, 6}
	attribute := []byte{0x24, 0, 7, 99, 1, 'x', 1, 'y'}
	for name, test := range map[string]struct {
		update  []byte
		bounded bool
	}{
		"an empty update":                      {[]byte{0, 0}, true},
		"101 values":                           {nestedValue(101), true},
		"102 values":                           {nestedValue(102), false},
		"100,000 values":                       {nestedValue(100_000), false},
		"100 elements":                         {nestedElements(0, 100), true},
		"101 elements":                         {nestedElements(0, 101), false},
		"50,000 elements":                      {nestedElements(0, 50_000), false},
		"a neighbor of the hundredth":          {nestedElements(0, 100, text), true},
		"a neighbor's child":                   {nestedElements(0, 100, text, inText), false},
		"an attribute of the hundredth":        {nestedElements(0, 100, attribute), true},
		"an article with images":               {article(t, "a", "b"), true},
		"bytes that aren't an update":          {[]byte("not an update"), false},
		"no bytes":                             {nil, false},
		"an update that ends before its block": {[]byte{1, 200, 1, 7, 0}, false},
	} {
		if got := IsBounded(test.update); got != test.bounded {
			t.Errorf("%s: bounded %t", name, got)
		}
	}
}

func TestALongFlatDocumentIsBounded(t *testing.T) {
	doc := crdt.New()
	doc.Transact(func(txn *crdt.Transaction) {
		fragment := txn.GetXmlFragment(fragment)
		for i := range 500 {
			paragraph, text := crdt.NewYXmlElement("paragraph"), crdt.NewYXmlText()
			fragment.InsertElement(txn, fragment.Len(), paragraph)
			paragraph.InsertText(txn, 0, text)
			for _, word := range []string{"Begin ", "small ", "đủ 🔥. "} {
				text.Insert(txn, 0, word, nil)
				text.Insert(txn, text.Len(), word, crdt.Attributes{"bold": true})
			}
			if i%7 == 0 {
				fragment.Delete(txn, 0, 1)
			}
		}
	})
	if !IsBounded(crdt.EncodeStateAsUpdateV1(doc, nil)) {
		t.Error("the document isn't bounded")
	}
}

type oneDraft struct{ state []byte }

func (d *oneDraft) Find(context.Context, collaboration.Document) (*collaboration.Draft, error) {
	return &collaboration.Draft{State: d.state, Version: 1}, nil
}

func (d *oneDraft) Replace(_ context.Context, _ collaboration.Document, _ int64, state []byte) (bool, error) {
	d.state = state

	return true, nil
}

func TestADraftTakesNoUpdateThatNestsItTooDeep(t *testing.T) {
	start, deeper := nestedElements(0, 60), nestedElements(60, 60)
	if !IsBounded(start) || !IsBounded(deeper) {
		t.Fatal("each update alone isn't bounded")
	}
	store := &oneDraft{start}
	merged, err := Merge(t.Context(), store, collaboration.Document{}, deeper)
	if merged || err == nil || !strings.Contains(err.Error(), "Yjs update") {
		t.Errorf("merged %t with the error %v", merged, err)
	}
	if !bytes.Equal(store.state, start) {
		t.Error("the draft changed")
	}
	if merged, err := Merge(t.Context(), store, collaboration.Document{}, nestedElements(60, 40)); !merged || err != nil {
		t.Errorf("an update to 100 levels merged %t with the error %v", merged, err)
	}
	if _, err := Find(t.Context(), &oneDraft{nestedElements(0, 101)}, collaboration.Document{}); err == nil {
		t.Error("a stored draft of 101 levels is found")
	}
}
