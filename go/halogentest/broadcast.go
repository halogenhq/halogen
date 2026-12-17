package halogentest

import (
	"encoding/json/v2"
	"fmt"
	"slices"
	"testing"

	"go.laravel.com/broadcast"
	"go.laravel.com/broadcasttest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/contract"
	"halogenhq.dev/halogen/schema"
)

// AssertRecordBroadcast fails t unless a panel that broadcasts sent a
// halogen.RecordsChanged that names the record of the resource slug whose
// primary key is key, on the record's channel,
// private-halogen.{panel}.{resource}.{key}, under the write's tenant in a
// panel with tenants, which its open edit forms follow, through Laravel's
// broadcast fake:
//
//	broadcasts := broadcasttest.New(client)
//	// ... an editor saves the post ...
//	halogentest.AssertRecordBroadcast(t, broadcasts, "posts", post.ID)
//
// A record whose key has no channel of its own is told on its resource's
// channel alone, which the assertion then looks for.
func AssertRecordBroadcast(t testing.TB, fake *broadcasttest.Fake, slug string, key any) {
	t.Helper()
	want := fmt.Sprint(key)
	var heard []string
	for _, sent := range fake.Broadcasted[halogen.RecordsChanged]() {
		heard = append(heard, string(sent.Data))
		changed := sent.Event.(halogen.RecordsChanged)
		at := slices.IndexFunc(changed.Keys, func(key schema.RecordKey) bool { return key.String() == want })
		if changed.Resource != slug || at < 0 {
			continue
		}
		changed.Keys = changed.Keys[at : at+1]
		channels := changed.BroadcastOn()
		channel := channels[len(channels)-1].String()
		if slices.ContainsFunc(sent.Channels, func(c broadcast.Channel) bool { return c.String() == channel }) {
			return
		}
	}
	t.Errorf("no RecordsChanged of the %s record %s was broadcast on its channel; the broadcasts were: %s", slug, want, notificationsListed(heard))
}

// LiveProp is a live prop of a page: the broadcasts that reload it, and the
// milliseconds that the page gathers them for before it does.
type LiveProp struct {
	Listeners []LiveListener `json:"listeners"`
	Throttle  *int64         `json:"throttle"`
}

// LiveListener is the events on one channel that reload a live prop.
type LiveListener struct {
	Channel struct {
		// Name is the channel's name without its private- or presence-
		// prefix, such as halogen.admin.forge.posts.
		Name string `json:"name"`
		// Type is private or presence.
		Type string `json:"type"`
	} `json:"channel"`
	Events []string `json:"events"`
}

// LiveProps returns the live props of the page that response holds, by
// their paths, such as records:
//
//	live := halogentest.LiveProps(t, page)
//	if live["records"].Listeners[0].Channel.Name != "halogen.admin.forge.posts" { ... }
func LiveProps(t testing.TB, response *webtest.Response) map[string]LiveProp {
	t.Helper()
	body := response.Body
	if response.Header.Get("X-Inertia") == "" {
		found := contract.PageScript.FindStringSubmatch(body)
		if found == nil {
			t.Fatal("the response isn't an Inertia page")
		}
		body = found[1]
	}
	var page struct {
		LiveProps map[string]LiveProp `json:"liveProps"`
	}
	if err := json.Unmarshal([]byte(body), &page); err != nil {
		t.Fatalf("the page's live props don't read: %v", err)
	}

	return page.LiveProps
}
