package permissions_test

import (
	"context"
	"encoding/json/v2"
	"slices"
	"testing"

	spatie "github.com/spatie/laravel-permission-go"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
)

// abilitiesOf returns the names that the role whose key is id grants in the
// panel whose ID is guard, sorted.
func abilitiesOf(t *testing.T, ctx context.Context, guard string, id int64) []string {
	t.Helper()
	permissions, err := spatie.From(ctx).RolePermissions(ctx, spatie.ID(id), guard)
	if err != nil {
		t.Fatal(err)
	}
	names := make([]string, len(permissions))
	for i, permission := range permissions {
		names[i] = permission.Name
	}
	slices.Sort(names)

	return names
}

func TestARoleEditorCannotGrantAnAbilityTheyLack(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	reader := role(t, ctx, "admin", "reader", "PostPolicy::view_any")
	url := "/admin/roles/" + key(reader.ID)

	// Bao's role doesn't hold PostPolicy::delete.
	client.ActingAs(&bao).WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"name": "reader", "abilities": []string{"PostPolicy::view_any", "PostPolicy::delete"}}).
		AssertInvalid("abilities")
	client.ActingAs(&bao).PostJSON("/admin/roles", map[string]any{"name": "remover", "abilities": []string{"PostPolicy::delete"}}).
		AssertInvalid("abilities")
	if granted := abilitiesOf(t, ctx, "admin", reader.ID); !slices.Equal(granted, []string{"PostPolicy::view_any"}) {
		t.Errorf("the reader grants %v", granted)
	}
	if names := roleNames(t, ctx); slices.Contains(names, "remover") {
		t.Errorf("the roles are %v", names)
	}

	client.ActingAs(&bao).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"name": "reader", "abilities": []string{"PostPolicy::view_any", "PostPolicy::view"}}).
		AssertFound()
	if granted := abilitiesOf(t, ctx, "admin", reader.ID); !slices.Equal(granted, []string{"PostPolicy::view", "PostPolicy::view_any"}) {
		t.Errorf("the reader grants %v", granted)
	}
}

func TestAGrantTakesEffectOnTheNextRequest(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	reader := role(t, ctx, "admin", "reader")
	give(t, ctx, "admin", dan, reader)
	url := "/admin/roles/" + key(reader.ID)

	client.ActingAs(&dan).Get("/admin/posts").AssertForbidden()
	client.ActingAs(&ada).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"name": "reader", "abilities": []string{"PostPolicy::view_any"}}).AssertFound()
	client.ActingAs(&dan).Get("/admin/posts").AssertOK()
	client.ActingAs(&ada).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"name": "reader", "abilities": []string{}}).AssertFound()
	client.ActingAs(&dan).Get("/admin/posts").AssertForbidden()
}

// options are a matrix's options as the field-options endpoint answers them.
type options struct {
	OptionGroups []struct {
		Label   string `json:"label"`
		Options []struct {
			Value       string `json:"value"`
			Label       string `json:"label"`
			Description string `json:"description"`
		} `json:"options"`
	} `json:"optionGroups"`
	DisabledOptions []string `json:"disabledOptions"`
}

func (o options) group(label string) map[string]string {
	for _, group := range o.OptionGroups {
		if group.Label == label {
			labels := map[string]string{}
			for _, option := range group.Options {
				labels[option.Value] = option.Label
			}
			return labels
		}
	}

	return nil
}

func TestTheMatrixGroupsThePanelsAbilitiesUnderTheirLabels(t *testing.T) {
	client := newApp(t, panel())
	seed(t, client.Context(), "admin")

	matrix := client.ActingAs(&bao).GetJSON("/admin/roles/fields/abilities/options").AssertOK().JSON[options]()
	var labels []string
	for _, group := range matrix.OptionGroups {
		labels = append(labels, group.Label)
	}
	if want := []string{"Roles", "Users", "Posts"}; !slices.Equal(labels, want) {
		t.Errorf("the matrix's groups are %v", labels)
	}
	posts := matrix.group("Posts")
	for name, label := range map[string]string{"PostPolicy::view_any": "List", "PostPolicy::update": "Edit", "PostPolicy::delete": "Delete"} {
		if posts[name] != label {
			t.Errorf("%s reads %q", name, posts[name])
		}
	}
	if matrix.OptionGroups[2].Options[0].Description != matrix.OptionGroups[2].Options[0].Value {
		t.Errorf("an option's description is %q", matrix.OptionGroups[2].Options[0].Description)
	}
	// Bao deletes no post, and Ada holds every ability.
	if !slices.Contains(matrix.DisabledOptions, "PostPolicy::delete") || slices.Contains(matrix.DisabledOptions, "PostPolicy::update") {
		t.Errorf("Bao can't check %v", matrix.DisabledOptions)
	}
	if held := client.ActingAs(&ada).GetJSON("/admin/roles/fields/abilities/options").AssertOK().JSON[options](); len(held.DisabledOptions) != 0 {
		t.Errorf("Ada can't check %v", held.DisabledOptions)
	}
}

var createPost = ability.New("PostPolicy", "create", func(context.Context, *user) error { return nil })

func TestAnAbilityOfAnotherPolicyNamesWhatItIsAbout(t *testing.T) {
	client := newApp(t, panel().NavigationItems(navigation.NewItem("New post").URL("/admin/posts/create").VisibleFor(createPost)))
	seed(t, client.Context(), "admin")

	matrix := client.ActingAs(&ada).GetJSON("/admin/roles/fields/abilities/options").AssertOK().JSON[options]()
	if first := matrix.OptionGroups[0]; len(first.Options) != 1 || first.Options[0].Value != "PostPolicy::create" || first.Options[0].Label != "Create posts" {
		t.Errorf("the panel's group is %+v", first)
	}
}

func TestNamesThatThePanelNoLongerChecksShowApartAndCanBeRemoved(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	legacy := role(t, ctx, "admin", "legacy", "PostPolicy::view_any", "ArticlePolicy::view_any")
	url := "/admin/roles/" + key(legacy.ID)

	matrix := client.ActingAs(&ada).GetJSON("/admin/roles/fields/abilities/options?record=" + key(legacy.ID)).AssertOK().JSON[options]()
	last := matrix.OptionGroups[len(matrix.OptionGroups)-1]
	if last.Label != "No longer checked" || len(last.Options) != 1 || last.Options[0].Value != "ArticlePolicy::view_any" || last.Options[0].Label != "List article" {
		t.Errorf("the last group is %+v", last)
	}
	client.ActingAs(&ada).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"name": "legacy", "abilities": []string{"PostPolicy::view_any"}}).AssertFound()
	if granted := abilitiesOf(t, ctx, "admin", legacy.ID); !slices.Equal(granted, []string{"PostPolicy::view_any"}) {
		t.Errorf("the role grants %v", granted)
	}
}

func TestASaveKeepsTheGrantsThatTheEditorDoesNotSeeOrHold(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	writer := findRole(t, ctx, "admin", "writer")
	grant(t, ctx, "admin", writer, "ArticlePolicy::view_any")

	// Bao holds the posts' view_any, view and update, and neither their export, which the panel doesn't check, nor the articles'.
	client.ActingAs(&bao).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/roles/"+key(writer.ID), map[string]any{"name": "writer", "abilities": []string{"PostPolicy::view_any"}}).
		AssertFound()
	want := []string{"ArticlePolicy::view_any", "PostPolicy::export", "PostPolicy::view_any"}
	if granted := abilitiesOf(t, ctx, "admin", writer.ID); !slices.Equal(granted, want) {
		t.Errorf("the writer grants %v", granted)
	}

	halogentest.AssertActivityLogged(t, ctx, activityLog, "/admin", "roles", writer.ID, func(entry halogen.StoredActivity[user]) bool {
		for _, change := range entry.Changes {
			var before, after []string
			if change.Field == "abilities" && json.Unmarshal(change.Old, &before) == nil && json.Unmarshal(change.New, &after) == nil {
				return entry.Actor == key(bao.ID) && len(before) == 5 && slices.Equal(after, want)
			}
		}
		return false
	})
}
