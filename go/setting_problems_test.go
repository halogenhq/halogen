package halogen_test

import (
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	databasenotifications "halogenhq.dev/halogen/notifications"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func TestASettingOfAFeatureThatThePanelLeavesOutFailsTheBoot(t *testing.T) {
	panel := func() *halogen.Panel[user] {
		return halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer())
	}
	bell := "sets up the bell, and the panel has none: add DatabaseNotifications"
	search := "sets up the global search, and the panel has none: drop it, or WithoutGlobalSearch"
	logo := "goes with a logo, and the panel has none: add BrandLogo"
	for want, set := range map[string]*halogen.Panel[user]{
		"DatabaseNotificationsPosition " + bell:        panel().DatabaseNotificationsPosition(schema.DatabaseNotificationsPositionSidebar),
		"DatabaseNotificationsPollingInterval " + bell: panel().DatabaseNotificationsPollingInterval(time.Minute),
		"WithoutDatabaseNotificationsPolling " + bell:  panel().WithoutDatabaseNotificationsPolling(),
		"GlobalSearchDebounce " + search:               panel().GlobalSearchDebounce(time.Second).WithoutGlobalSearch(),
		"GlobalSearchKeyBindings " + search:            panel().WithoutGlobalSearch().GlobalSearchKeyBindings("mod+j"),
		"WithoutSplitGlobalSearchTerms " + search:      panel().WithoutGlobalSearch().WithoutSplitGlobalSearchTerms(),
		"DarkModeBrandLogo " + logo:                    panel().DarkModeBrandLogo("/dark.svg"),
		"BrandLogoHeight " + logo:                      panel().BrandLogoHeight("2rem"),
		"ActivityLogRetention needs the activity log, which the panel doesn't keep: add ActivityLog": panel().ActivityLogRetention(time.Hour),
	} {
		if err := set.Check(); err == nil || !strings.HasSuffix(err.Error(), "halogen: the admin panel: "+want) {
			t.Errorf("the boot fails with %v, without %q", err, want)
		}
	}
	whole := panel().DatabaseNotificationsPollingInterval(time.Minute).DatabaseNotifications(databasenotifications.New("notifications")).
		BrandLogoHeight("2rem").BrandLogo("/logo.svg").GlobalSearchDebounce(time.Second)
	if err := whole.Check(); err != nil {
		t.Errorf("a setting before its feature fails the boot: %v", err)
	}
}

type tall struct{}

func (tall) ID() string  { return "tall" }
func (tall) Schema() int { return schema.VersionNumber }
func (tall) Register(panel *halogen.Panel[user]) {
	panel.BrandLogoHeight("3rem").WithoutDatabaseNotificationsPolling()
}

func TestAPluginMaySetAFeatureThatThePanelLeavesOut(t *testing.T) {
	if err := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Plugins(tall{}).Check(); err != nil {
		t.Errorf("the boot fails with %v", err)
	}
}

func TestAListThatFollowsBroadcastsNeedsAPanelThatBroadcasts(t *testing.T) {
	panel := func() *halogen.Panel[user] {
		return halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).
			Resources(panels.NewResource[post]().Policy(open[post]()).WithoutCreatePage().WithoutEditPage().
				Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)).AutoRefresh() }))
	}
	want := "the admin panel's posts resource's list has AutoRefresh, which follows the panel's broadcasts: add Broadcasting to the panel"
	if err := panel().Check(); err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot fails with %v, without %q", err, want)
	}
	if err := panel().Broadcasting().Check(); err != nil {
		t.Errorf("the boot fails with %v", err)
	}
}
