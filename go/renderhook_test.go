package halogen

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/schema"
)

func TestARenderHookWithoutAComponentOrPropsStopsTheBoot(t *testing.T) {
	panel := NewPanel("admin", func(context.Context, *storyUser) error { return nil }).RenderHooks(
		NewRenderHook[storyUser](schema.RenderHookSidebarNavEnd, " ").Props(map[string]int{"count": 1}),
		NewRenderHook[storyUser](schema.RenderHookBodyEnd, "forge-banner"),
		NewRenderHook[storyUser](schema.RenderHookBodyEnd, "forge-clock").Props(func() {}),
	)

	var message strings.Builder
	for _, problem := range panel.renderHookProblems() {
		message.WriteString(problem.Error() + "\n")
	}
	for _, want := range []string{
		"render hook sidebarNavEnd has no component",
		"render hook bodyEnd's forge-banner has no props",
		"render hook bodyEnd's its props don't encode as JSON",
	} {
		if !strings.Contains(message.String(), want) {
			t.Errorf("the problems don't say %q:\n%s", want, message.String())
		}
	}
}

func TestAGuestSeesOnlyTheDocumentsAndTheGuestFormsPublicHooks(t *testing.T) {
	never := func() auth.Ability[storyUser] {
		return func(context.Context, *storyUser) error { return auth.Deny("No.") }
	}
	computed := func(context.Context, *storyUser, HookPage) (any, error) { return 1, nil }
	panel := NewPanel("admin", func(context.Context, *storyUser) error { return nil }).RenderHooks(
		NewRenderHook[storyUser](schema.RenderHookLoginFormAfter, "forge-help").Props("Ask the desk."),
		NewRenderHook[storyUser](schema.RenderHookSidebarNavEnd, "forge-deadlines").Props(nil),
		NewRenderHook[storyUser](schema.RenderHookBodyEnd, "forge-clock").PropsFunc(computed),
		NewRenderHook[storyUser](schema.RenderHookHeadEnd, "forge-secret").Props(nil).VisibleFor(never),
	)

	guest, err := panel.visibleHooks(context.Background(), false)
	if err != nil {
		t.Fatal(err)
	}
	if len(guest) != 1 || guest[0].Component != "forge-help" {
		t.Errorf("a guest sees %+v", guest)
	}
	if key := panel.renderHooks[2].item.PropsKey; key == nil || *key != "2" || string(panel.renderHooks[2].item.Props) != "null" {
		t.Errorf("the computed hook's props are %s under %v", panel.renderHooks[2].item.Props, key)
	}
}
