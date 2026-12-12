package halogentest

import (
	"encoding/base64"
	"fmt"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/broadcast"
	"go.laravel.com/broadcasttest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"
)

// CollaborationDraft fetches the draft of the collaborative field of the
// record whose page is at record, such as /admin/forge/posts/5, as a browser
// that joins its document does, which answers a CollaborationSync: the
// draft's whole state, or null before the document has a draft.
func CollaborationDraft(browser *webtest.Client, record, field string) *webtest.Response {
	return browser.GetJSON(documentPath(record, field))
}

// StartDraft starts the draft of the collaborative field of the record
// whose page is at record with update, a Yjs update in its first encoding,
// as the first browser to open the form does from the field's saved value.
// It answers whether the draft took it, a CollaborationAccepted, which it
// doesn't when another browser started the draft first.
func StartDraft(browser *webtest.Client, record, field string, update []byte) *webtest.Response {
	return browser.PostJSON(documentPath(record, field), map[string]any{"update": base64.StdEncoding.EncodeToString(update), "initial": true})
}

// SyncDraft sends update, a Yjs update in its first encoding, to the draft
// of the collaborative field of the record whose page is at record, as a
// browser does with its user's edits. It answers whether the draft took it,
// which it doesn't when the document has no draft.
func SyncDraft(browser *webtest.Client, record, field string, update []byte) *webtest.Response {
	return browser.PostJSON(documentPath(record, field), map[string]any{"update": base64.StdEncoding.EncodeToString(update), "initial": false})
}

// ReadDraft returns the state of the draft that response, the answer of
// CollaborationDraft, holds, checked against the contract, or nil before
// the document has a draft.
func ReadDraft(t testing.TB, response *webtest.Response) []byte {
	t.Helper()
	var sync schema.CollaborationSync
	readDefinition(t, response.AssertOK(), "broadcast.schema.json#/$defs/CollaborationSync", &sync)
	if sync.Update == nil {
		return nil
	}
	state, err := base64.StdEncoding.DecodeString(*sync.Update)
	if err != nil {
		t.Fatalf("the draft %q isn't base64: %v", *sync.Update, err)
	}

	return state
}

// documentPath is the sync route of the document of field of the record
// whose page is at record.
func documentPath(record, field string) string {
	return record + "/fields/" + field + "/collaboration"
}

// AssertDraftSynced fails t unless an update of the collaborative field of
// the record of the resource slug whose primary key is key reached its
// draft and changed no record: the panel relayed it to the document's other
// browsers on its channel,
// private-halogen-collaboration.{panel}.{resource}.{key}.{field}, which it
// does only once the draft took it, and broadcast no write of the record.
func AssertDraftSynced(t testing.TB, fake *broadcasttest.Fake, slug string, key any, field string) {
	t.Helper()
	if len(relayed(fake, slug, key, field)) == 0 {
		t.Errorf("no update of %s of the %s record %v was relayed on its document's channel; the relays were on: %s", field, slug, key, channelsOf(fake.Named("halogen.collaboration")))
	}
	if written := written(fake, slug, key); len(written) > 0 {
		t.Errorf("the update of %s changed the %s record %v, which was written: %s", field, slug, key, channelsOf(written))
	}
}

// AssertDraftNotSynced fails t when an update of the collaborative field of
// the record of the resource slug whose primary key is key reached its
// draft, as when the user may not join its document.
func AssertDraftNotSynced(t testing.TB, fake *broadcasttest.Fake, slug string, key any, field string) {
	t.Helper()
	if relayed := relayed(fake, slug, key, field); len(relayed) > 0 {
		t.Errorf("an update of %s of the %s record %v was relayed on: %s", field, slug, key, channelsOf(relayed))
	}
}

// AssertAttachmentsSettled fails t unless a save of the record of the
// resource slug whose primary key is key settled the images attached in the
// document of its collaborative field: the record was written, and the
// draft's change, which puts their stored paths in place of their tokens,
// was relayed on the document's channel to every open editor.
func AssertAttachmentsSettled(t testing.TB, fake *broadcasttest.Fake, slug string, key any, field string) {
	t.Helper()
	if len(written(fake, slug, key)) == 0 {
		t.Errorf("the %s record %v wasn't saved, which settles the attachments of %s; the writes broadcast were on: %s", slug, key, field, channelsOf(fake.Named("RecordsChanged")))
	}
	if len(relayed(fake, slug, key, field)) == 0 {
		t.Errorf("the draft of %s of the %s record %v wasn't settled on its document's channel; the relays were on: %s", field, slug, key, channelsOf(fake.Named("halogen.collaboration")))
	}
}

// relayed returns the updates relayed on the channel of the document of
// field of the record, in any panel.
func relayed(fake *broadcasttest.Fake, slug string, key any, field string) []broadcasttest.Broadcast {
	suffix := "." + strings.ReplaceAll(slug, "/", ";") + "." + keyString(key) + "." + field
	var found []broadcasttest.Broadcast
	for _, sent := range fake.Named("halogen.collaboration") {
		if slices.ContainsFunc(sent.Channels, func(channel broadcast.Channel) bool {
			return strings.HasPrefix(channel.String(), "private-halogen-collaboration.") && strings.HasSuffix(channel.String(), suffix)
		}) {
			found = append(found, sent)
		}
	}

	return found
}

// written returns the broadcasts of the writes of the slug record key.
func written(fake *broadcasttest.Fake, slug string, key any) []broadcasttest.Broadcast {
	var found []broadcasttest.Broadcast
	for _, sent := range fake.Named("RecordsChanged") {
		payload := sent.Payload()
		if payload["resource"] == slug && keyString(payload["key"]) == keyString(key) {
			found = append(found, sent)
		}
	}

	return found
}

// keyString returns a record's key as its channels write it, a number's
// digits whatever JSON read it as.
func keyString(key any) string {
	if number, ok := key.(float64); ok {
		return strconv.FormatFloat(number, 'f', -1, 64)
	}

	return fmt.Sprint(key)
}

// channelsOf returns the channels of broadcasts, for a failure's message.
func channelsOf(broadcasts []broadcasttest.Broadcast) string {
	var channels []string
	for _, sent := range broadcasts {
		for _, channel := range sent.Channels {
			channels = append(channels, channel.String())
		}
	}

	return notificationsListed(channels)
}
