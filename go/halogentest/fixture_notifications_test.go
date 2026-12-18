package halogentest_test

import (
	"context"
	"os"
	"strings"
	"testing"
	"time"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

type keeper struct{ ID int64 }

func (keeper) AuthIdentifier() string    { return "1" }
func (keeper) AuthPassword() string      { return "" }
func (keeper) AuthRememberToken() string { return "" }

func keepers() auth.Ability[keeper] {
	return func(context.Context, *keeper) error { return nil }
}

// rebuild is a long task that a plugin's maintenance page starts on the
// queue.
type rebuild struct{}

func (rebuild) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Rebuild").Queue("maintenance").Timeout(time.Hour).WithoutOverlapping()
}

func (rebuild) Authorize(context.Context, *keeper) error { return nil }

func (rebuild) Handle(context.Context, *keeper, struct{}) (*action.Result, error) {
	return action.Success("Rebuilt."), nil
}

type upkeep struct{}

func (upkeep) ID() string  { return "upkeep" }
func (upkeep) Schema() int { return schema.VersionNumber }
func (upkeep) Register(panel *halogen.Panel[keeper]) {
	panel.Pages(halogen.NewPage[struct{}]("Maintenance", keepers).Slug("maintenance").HeaderActions(action.NewPageAction(rebuild{})))
}

func upkeepPanel() *halogen.Panel[keeper] {
	return halogen.NewPanel("admin", keepers).Renderer(halogentest.NewFixtureRenderer()).Plugins(upkeep{})
}

func TestAPanelWithAQueuedActionNeedsNotifications(t *testing.T) {
	if err := upkeepPanel().Check(); err == nil || !strings.Contains(err.Error(), "database notification") {
		t.Errorf("the panel checks %v", err)
	}
}

func TestAPluginWithAQueuedActionConformsOnTheTestKitsNotifications(t *testing.T) {
	panel := upkeepPanel().DatabaseNotifications(halogentest.FixtureNotifications())
	halogentest.AssertPluginConforms(t, panel, "upkeep", os.DirFS(t.TempDir()))
	if len(halogentest.FixtureMigrations) != 1 || !strings.HasSuffix(halogentest.FixtureMigrations[0].Name, "_create_halogen_fixture_notifications_table") {
		t.Errorf("the fixture migrates %v", halogentest.FixtureMigrations)
	}
}
