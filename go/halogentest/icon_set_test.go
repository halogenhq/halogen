package halogentest

import (
	"slices"
	"testing"

	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/schema"
)

func TestAnIconSetConformsWhenItDrawsEveryPlace(t *testing.T) {
	aliases := []schema.IconAlias{
		schema.IconAliasDashboardNavigationItem, schema.IconAliasSidebarGroupCollapseButton,
		schema.IconAliasTopbarOpenDatabaseNotificationsButton, schema.IconAliasThemeSwitcherLightButton,
		schema.IconAliasThemeSwitcherDarkButton, schema.IconAliasThemeSwitcherSystemButton,
		schema.IconAliasUserMenuLogoutButton, schema.IconAliasTablesSearchField,
		schema.IconAliasTablesFiltersTriggerButton, schema.IconAliasCreateAction, schema.IconAliasViewAction,
		schema.IconAliasEditAction, schema.IconAliasDeleteAction, schema.IconAliasAttachAction,
		schema.IconAliasDetachAction, schema.IconAliasAssociateAction, schema.IconAliasDissociateAction,
		schema.IconAliasExportAction, schema.IconAliasImportAction, schema.IconAliasRestoreAction,
		schema.IconAliasForceDeleteAction,
	}
	set := testhook.IconSet{
		ID:       "kit-icons",
		Drawings: []byte(`{"kit-icons-square": [["rect", {"x": "4", "y": "4", "width": "16", "height": "16"}]]}`),
		Icons:    map[schema.IconAlias]schema.Icon{},
	}
	for _, alias := range aliases {
		set.Icons[alias] = schema.CustomIcon("kit-icons-square")
	}
	if problems := iconSetProblems(set); len(problems) > 0 {
		t.Fatalf("the set doesn't conform: %v", problems)
	}

	set.Icons[schema.IconAliasEditAction] = schema.IconPencil
	set.Icons[schema.IconAliasViewAction] = schema.CustomIcon("kit-icons-eye")
	delete(set.Icons, schema.IconAliasDeleteAction)
	want := []string{
		"it gives viewAction the icon custom:kit-icons-eye, which it doesn't draw: draw it, or give the alias one that it draws",
		"it gives editAction no icon that it draws: give it one of its own with Icons",
		"it gives deleteAction no icon that it draws: give it one of its own with Icons",
	}
	if problems := iconSetProblems(set); !slices.Equal(problems, want) {
		t.Errorf("the problems are %q, not %q", problems, want)
	}
}
