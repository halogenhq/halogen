package halogen

import (
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"
	"testing"

	"go.laravel.com/broadcast"

	"halogenhq.dev/halogen/schema"
)

func TestTheChannelsNameThePanelItsTenantTheResourceAndTheRecord(t *testing.T) {
	for _, c := range []struct{ path, tenant, slug, want string }{
		{"/admin", "", "posts", "halogen.admin.posts"},
		{"/admin", "forge", "posts", "halogen.admin.forge.posts"},
		{"/", "", "posts", "halogen.root.posts"},
		{"/team/admin", "", "website/redirects", "halogen.team;admin.website;redirects"},
		{"write.example.com/admin", "", "posts", "halogen.write.example.com;admin.posts"},
		{"admin.example.com/", "forge", "posts", "halogen.admin.example.com;root.forge.posts"},
	} {
		if got := resourceChannel(c.path, c.tenant, c.slug); got != c.want {
			t.Errorf("the channel of %s's %s under %q is %s, not %s", c.path, c.slug, c.tenant, got, c.want)
		}
	}
	if got, ok := recordChannel("/admin", "forge", "posts", "5"); !ok || got != "halogen.admin.forge.posts.5" {
		t.Errorf("post 5's channel is %q, %v", got, ok)
	}
}

func TestARecordWhoseKeyAChannelCantHoldHasNoChannelOfItsOwn(t *testing.T) {
	for _, key := range []string{"v1.2", "a b", ""} {
		if got, ok := recordChannel("/admin", "", "releases", key); ok {
			t.Errorf("the record %q has the channel %s", key, got)
		}
	}
}

func TestARecordsChangedCarriesTheIDsOfTheRecordsAndTheirWriterAlone(t *testing.T) {
	forge := "forge"
	changed := RecordsChanged{Panel: "/admin", Tenant: &forge, Resource: "posts", Keys: []schema.RecordKey{wireKey(int64(5)), wireKey(int64(6))}, Actor: wireKey("3"), Deleted: true}
	got, err := json.Marshal(changed)
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"panel":"/admin","tenant":"forge","resource":"posts","keys":[5,6],"actor":3,"deleted":true}`; string(got) != want {
		t.Errorf("the broadcast is %s, not %s", got, want)
	}
	var channels []string
	for _, channel := range changed.BroadcastOn() {
		channels = append(channels, channel.String())
	}
	if want := []string{"private-halogen.admin.forge.posts", "private-halogen.admin.forge.posts.5", "private-halogen.admin.forge.posts.6"}; !slices.Equal(channels, want) {
		t.Errorf("it broadcasts on %v, not %v", channels, want)
	}

	untenanted := RecordsChanged{Panel: "/admin", Resource: "releases", Keys: []schema.RecordKey{wireKey("v1.2")}, Actor: wireKey(int64(1))}
	got, err = json.Marshal(untenanted)
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"panel":"/admin","tenant":null,"resource":"releases","keys":["v1.2"],"actor":1,"deleted":false}`; string(got) != want {
		t.Errorf("the broadcast is %s, not %s", got, want)
	}
	if on := untenanted.BroadcastOn(); len(on) != 1 || on[0] != broadcast.Private("halogen.admin.releases") {
		t.Errorf("a record without a channel of its own broadcasts on %v", on)
	}
}

func writesOf(resource string, deleted bool, keys ...any) RecordsChanged {
	changed := RecordsChanged{Panel: "/admin", Resource: resource, Actor: wireKey(int64(3)), Deleted: deleted}
	for _, key := range keys {
		changed.Keys = append(changed.Keys, wireKey(key))
	}

	return changed
}

func changesOf(run *gathering) []RecordsChanged {
	changes, _ := run.end()

	return changes
}

func TestARunTellsTheNavigationOnceOfAWriteThatABadgeCounts(t *testing.T) {
	run := &gathering{}
	run.add(writesOf("posts", false, 1), false)
	run.add(writesOf("comments", false, 2), true)
	run.add(writesOf("comments", false, 3), true)
	if _, badges := run.end(); !badges {
		t.Error("the run tells the navigation of the comments")
	}
	unbadged := &gathering{}
	unbadged.add(writesOf("posts", false, 1), false)
	if _, badges := unbadged.end(); badges {
		t.Error("the posts have no badge")
	}
	if got := navigationChannel("/admin", "forge"); got != "halogen-navigation.admin.forge" {
		t.Errorf("the navigation's channel is %s", got)
	}
}

func TestARunTellsOfAHundredRecordsInEachEvent(t *testing.T) {
	run := &gathering{}
	for key := range 250 {
		run.add(writesOf("posts", false, key+1), false)
	}
	events := eventsOf(changesOf(run))
	var told []int
	for _, event := range events {
		told = append(told, len(event.Keys))
	}
	if want := []int{100, 100, 50}; !slices.Equal(told, want) {
		t.Errorf("the events name %v records, not %v", told, want)
	}
	if first, last := events[0].Keys[0], events[2].Keys[49]; first != wireKey(1) || last != wireKey(250) {
		t.Errorf("the events name the records from %v to %v", first, last)
	}
	if run.add(writesOf("posts", false, 251), false) {
		t.Error("a write after the run waits for an event that nothing sends")
	}
}

func TestARunTellsOfEachRecordOnceAndOfADeletedOneAsDeleted(t *testing.T) {
	run := &gathering{}
	// A bulk delete tells of each record as deleted, then as one that the action ran on.
	for _, changed := range []RecordsChanged{
		writesOf("posts", true, 1), writesOf("posts", false, 1), writesOf("posts", true, 2), writesOf("posts", false, 2),
		writesOf("posts", false, 3), writesOf("posts", false, 3), writesOf("tags", false, 1),
	} {
		run.add(changed, false)
	}
	want := []RecordsChanged{writesOf("posts", true, 1, 2), writesOf("posts", false, 3), writesOf("tags", false, 1)}
	if got := eventsOf(changesOf(run)); !reflect.DeepEqual(got, want) {
		t.Errorf("the run's events are %+v, not %+v", got, want)
	}
}

func TestAnEventOfLongKeysStaysWithinWhatReverbTakes(t *testing.T) {
	run := &gathering{}
	for i := range 100 {
		run.add(writesOf("newsletter-subscribers", false, fmt.Sprintf("0199f3a2-7c5e-7d10-8f00-%012d", i)), false)
	}
	events := eventsOf(changesOf(run))
	records := 0
	for _, event := range events {
		records += len(event.Keys)
		payload, err := json.Marshal(event)
		if err != nil {
			t.Fatal(err)
		}
		var channels []string
		for _, channel := range event.BroadcastOn() {
			channels = append(channels, channel.String())
		}
		body, err := json.Marshal(map[string]any{"name": "RecordsChanged", "data": string(payload), "channels": channels, "socket_id": "1234567890.1234567890"})
		if err != nil {
			t.Fatal(err)
		}
		if len(body) > 10_000 {
			t.Errorf("an event of %d records takes %d bytes", len(event.Keys), len(body))
		}
	}
	if records != 100 || len(events) != 2 {
		t.Errorf("%d events name %d of the 100 records", len(events), records)
	}
}

func TestAKeyIsAnIntegerWhenItsTextIsOne(t *testing.T) {
	for key, want := range map[any]schema.RecordKey{
		int64(42):                    schema.IntKey(42),
		"42":                         schema.IntKey(42),
		"01JAAAAAAAAAAAAAAAAAAAAAAA": schema.StringKey("01JAAAAAAAAAAAAAAAAAAAAAAA"),
	} {
		if got := wireKey(key); got != want {
			t.Errorf("the key %v is %v, not %v", key, got, want)
		}
	}
}

func TestThePanelRefusesAChannelThatAListCantFollow(t *testing.T) {
	for _, c := range []struct {
		channel    string
		hasTenants bool
		want       string
	}{
		{"comments.{tenant}", true, ""},
		{"comments", false, ""},
		{"halogen.comments", false, "which is a name of the panel's own channels: give the event a channel outside `halogen.` and `halogen-`"},
		{"halogen-comments", false, "which is a name of the panel's own channels: give the event a channel outside `halogen.` and `halogen-`"},
		{"comments.{tenant}.{tenant}", true, "which holds `{tenant}` twice: keep one"},
		{"comments.{post}", false, "whose `{post}` the list can't fill: name it with fixed segments and `{tenant}`"},
		{"comments..new", false, "which isn't a channel's name: give it segments of ASCII letters, digits and `_ - = @ , ;`, joined by dots"},
		{"new comments", false, "which isn't a channel's name: give it segments of ASCII letters, digits and `_ - = @ , ;`, joined by dots"},
		{"comments", true, "which every tenant's lists would share: add the tenant's segment, as `comments.{tenant}`"},
		{"comments.{tenant}", false, "whose `{tenant}` a panel without tenants has none of: drop it"},
	} {
		if got := liveChannelProblem(c.channel, c.hasTenants); got != c.want {
			t.Errorf("the channel %s, with tenants %v: %q, not %q", c.channel, c.hasTenants, got, c.want)
		}
	}
}

func TestAPanelThatBroadcastsMakesItsListsLiveAndKeepsTheirPollForALostSocket(t *testing.T) {
	poll, toggle := int64(30000), true
	table := schema.Table{PollingInterval: &poll, PollingToggle: &toggle, Live: &schema.Live{Auto: &toggle}}

	quiet := table
	(&panelBroadcasting{}).liveTable(&quiet)
	if quiet.Live != nil || quiet.PollingInterval == nil {
		t.Errorf("a panel that doesn't broadcast sends %+v", quiet)
	}

	unconnected := table
	(&panelBroadcasting{enabled: true}).liveTable(&unconnected)
	if unconnected.Live == nil || !*unconnected.Live.Auto || unconnected.PollingInterval == nil || unconnected.PollingToggle == nil {
		t.Errorf("a panel without a Reverb connection sends %+v", unconnected)
	}

	connected := schema.Table{PollingInterval: &poll, PollingToggle: &toggle}
	(&panelBroadcasting{enabled: true, connection: &schema.Broadcasting{Key: "forge-key"}}).liveTable(&connected)
	if connected.Live == nil || connected.Live.Auto != nil || connected.PollingInterval == nil || connected.PollingToggle == nil {
		t.Errorf("a connected panel sends %+v", connected)
	}
}

func TestAPanelWithoutADomainLeavesTheRowsOfThePathThatItShares(t *testing.T) {
	staff, writers := &panel{path: "/admin"}, &panel{path: "/admin", serving: panelServing{domain: "write.example.com"}}
	if staff.rowsPath() != "/admin" || writers.rowsPath() != "/admin" {
		t.Errorf("a panel alone at its path keeps its rows at %q and %q", staff.rowsPath(), writers.rowsPath())
	}
	staff.sharesPath, writers.sharesPath = true, true
	if staff.rowsPath() != "*/admin" || writers.rowsPath() != "write.example.com/admin" {
		t.Errorf("two panels at one path keep their rows at %q and %q", staff.rowsPath(), writers.rowsPath())
	}
}
