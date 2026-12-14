package discussion

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"strings"
	"testing"
	"unicode/utf8"

	"halogenhq.dev/halogen/schema"
)

func keys(texts ...string) []jsontext.Value {
	values := make([]jsontext.Value, len(texts))
	for i, text := range texts {
		values[i] = jsontext.Value(text)
	}

	return values
}

func TestAnExcerptIsOneLineCutAtItsLength(t *testing.T) {
	if got := Excerpt("Cut the\n\nintro?"); got != "Cut the intro?" {
		t.Errorf("the excerpt is %q", got)
	}
	cut := Excerpt(strings.Repeat("word ", 60))
	if !strings.HasSuffix(cut, "…") || utf8.RuneCountInString(cut) > excerpt+1 {
		t.Errorf("the long excerpt is %q", cut)
	}
}

func TestMentionsLeaveOutTheAuthorAndRepeats(t *testing.T) {
	got := DistinctMentions(keys(`2`, `"2"`, `1`, `3`), "1")
	if want := keys(`2`, `3`); !reflect.DeepEqual(got, want) {
		t.Errorf("the mentions are %s, not %s", got, want)
	}
}

func TestMentionsStopAtTheLimit(t *testing.T) {
	var many []jsontext.Value
	for key := range 30 {
		encoded, _ := json.Marshal(key + 10)
		many = append(many, encoded)
	}
	if got := len(DistinctMentions(many, "1")); got != MaxMentions {
		t.Errorf("a message keeps %d mentions", got)
	}
}

func TestAMentionOfANonReaderIsUnnotified(t *testing.T) {
	got := UnnotifiedMentions(keys(`2`, `3`, `99`, `1`), keys(`2`), "1")
	if want := keys(`3`, `99`); !reflect.DeepEqual(got, want) {
		t.Errorf("the unnotified mentions are %s, not %s", got, want)
	}
}

func TestAForgedKeyOfAnotherTypeIsUnnotified(t *testing.T) {
	got := UnnotifiedMentions(keys(`{"id": 2}`), keys(`2`), "1")
	if want := keys(`{"id": 2}`); !reflect.DeepEqual(got, want) {
		t.Errorf("the unnotified mentions are %s, not %s", got, want)
	}
	// The contract writes a key as an integer or a string, so a forged
	// object's key reads as its JSON text.
	if key := MentionKey(got[0]); key.String() != `{"id":2}` || !key.IsString() {
		t.Errorf("the forged key reads %v", key)
	}
	if key := MentionKey(jsontext.Value(`999`)); key.IsString() || key.String() != "999" {
		t.Errorf("a number's key reads %v", key)
	}
}

func delivery(url string) Delivery {
	return Delivery{
		Panel:        "admin",
		ContextType:  "posts",
		ContextKey:   "1",
		Reason:       "mention",
		Notification: schema.Notification{Title: "Ann mentioned you", Actions: []schema.Action{{Name: "open", Label: "Open", URL: &url}}},
	}
}

func TestADeliveryRoundTripsThroughTheQueue(t *testing.T) {
	sent := delivery("/admin/posts/1")
	encoded, err := json.Marshal(sent)
	if err != nil {
		t.Fatal(err)
	}
	var fields map[string]any
	if err := json.Unmarshal(encoded, &fields); err != nil {
		t.Fatal(err)
	}
	if fields["context_type"] != "posts" || fields["contextType"] != nil || fields["reason"] != "mention" {
		t.Errorf("the delivery encodes as %s", encoded)
	}
	var read Delivery
	if err := json.Unmarshal(encoded, &read); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(read, sent) {
		t.Errorf("the delivery reads back as %+v", read)
	}
}

func TestTheChannelChecksTheActionURLs(t *testing.T) {
	if err := delivery("/admin/posts/1").Validate(); err != nil {
		t.Errorf("a relative URL fails with %v", err)
	}
	if err := delivery("javascript:x").Validate(); err == nil {
		t.Error("the channel delivers a script's URL")
	}
}
