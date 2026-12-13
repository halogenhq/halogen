package halogen

import (
	"encoding/json/v2"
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

func TestARecordsChangedCarriesTheIDsOfTheRecordAndItsWriterAlone(t *testing.T) {
	forge := "forge"
	changed := RecordsChanged{Panel: "/admin", Tenant: &forge, Resource: "posts", Key: wireKey(int64(5)), Actor: wireKey("3"), Deleted: true}
	got, err := json.Marshal(changed)
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"panel":"/admin","tenant":"forge","resource":"posts","key":5,"actor":3,"deleted":true}`; string(got) != want {
		t.Errorf("the broadcast is %s, not %s", got, want)
	}
	var channels []string
	for _, channel := range changed.BroadcastOn() {
		channels = append(channels, channel.String())
	}
	if want := []string{"private-halogen.admin.forge.posts", "private-halogen.admin.forge.posts.5"}; !slices.Equal(channels, want) {
		t.Errorf("it broadcasts on %v, not %v", channels, want)
	}

	untenanted := RecordsChanged{Panel: "/admin", Resource: "releases", Key: wireKey("v1.2"), Actor: wireKey(int64(1))}
	got, err = json.Marshal(untenanted)
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"panel":"/admin","tenant":null,"resource":"releases","key":"v1.2","actor":1,"deleted":false}`; string(got) != want {
		t.Errorf("the broadcast is %s, not %s", got, want)
	}
	if on := untenanted.BroadcastOn(); len(on) != 1 || on[0] != broadcast.Private("halogen.admin.releases") {
		t.Errorf("a record without a channel of its own broadcasts on %v", on)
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

func TestAPanelThatBroadcastsMakesItsListsLiveWithNoPollWhileConnected(t *testing.T) {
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
	if connected.Live == nil || connected.Live.Auto != nil || connected.PollingInterval != nil || connected.PollingToggle != nil {
		t.Errorf("a connected panel sends %+v", connected)
	}
}
