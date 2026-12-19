// Package assistant declares a panel's assistant: an AI that acts as the
// signed-in user, through the panel's own reads, writes and actions, and asks
// before each write.
package assistant

import (
	"context"
	"reflect"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/widgets"
)

// Assistant is the settings of a panel's assistant, which Panel.Assistant
// takes.
type Assistant struct {
	assistantBinding

	settings bind.Assistant
}

// Its own name keeps the binding's type out of the documentation.
type assistantBinding = bind.AssistantBinding

// The limits of an assistant unless set.
const (
	defaultDailyTokenBudget = 1_000_000
	defaultMaxSteps         = 10
	defaultRetention        = 90 * 24 * time.Hour
)

// New returns an assistant that every user whom the panel admits may open,
// with mod+j as its shortcut, which takes 10 messages of a user a minute,
// a million tokens of theirs a day, 10 calls of the model a message, and
// keeps a conversation 90 days after its last message:
//
//	panel.Conversations(store).Assistant(assistant.New().VisibleFor(policies.UseAssistant))
func New() *Assistant {
	a := &Assistant{settings: bind.Assistant{
		KeyBindings: []string{"mod+j"}, RateLimit: rate.PerMinute(10), DailyTokenBudget: new(int64(defaultDailyTokenBudget)),
		MaxSteps: defaultMaxSteps, Retention: defaultRetention,
	}}
	a.assistantBinding = a.bindAssistant

	return a
}

// VisibleFor opens the assistant to the users whom the ability that ability
// returns allows, as VisibleFor(policies.UseAssistant).
func (a *Assistant) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *Assistant {
	a.settings.VisibleFor, a.settings.User = users.NamedOf(ability), reflect.TypeFor[U]()

	return a
}

// Widgets offers the host's widgets to the assistant, which a screen shows
// with the values of their filters, as Widgets(widgets.New(PostsPerWeek{})).
func (a *Assistant) Widgets(items ...*widgets.Item) *Assistant {
	for _, item := range items {
		a.settings.Widgets = append(a.settings.Widgets, item)
	}

	return a
}

// ShareScreensFor lets the users whom the ability that ability returns
// allows share a saved screen with the panel's other users, who see it as
// they may and pin it to their sidebar, as
// ShareScreensFor(policies.ShareScreens). Nobody shares unless set.
func (a *Assistant) ShareScreensFor[U any, A ~func() auth.Ability[U]](ability A) *Assistant {
	a.settings.ShareScreens, a.settings.ShareScreensUser = users.NamedOf(ability), reflect.TypeFor[U]()

	return a
}

// Description sets the line under the heading of an empty conversation.
func (a *Assistant) Description[W i18n.Words](words W) *Assistant {
	label := i18n.LabelOf(words)
	a.settings.Description = &label

	return a
}

// Suggestions sets the questions that an empty conversation offers to start
// with, four at most.
func (a *Assistant) Suggestions[W i18n.Words](suggestions ...W) *Assistant {
	a.settings.Suggestions, a.settings.SuggestionsFunc, a.settings.SuggestionsUser = nil, nil, nil
	for _, suggestion := range suggestions {
		a.settings.Suggestions = append(a.settings.Suggestions, i18n.LabelOf(suggestion))
	}

	return a
}

// SuggestionsFunc sets the questions that an empty conversation offers to
// start with, which suggestions gives for each user, such as those that
// their role may run, in place of Suggestions. A conversation shows the
// first four.
func (a *Assistant) SuggestionsFunc[U any, W i18n.Words](suggestions func(user *U) []W) *Assistant {
	a.settings.Suggestions, a.settings.SuggestionsFunc, a.settings.SuggestionsUser = nil, nil, nil
	if suggestions != nil {
		a.settings.SuggestionsFunc = func(ctx context.Context) []i18n.Label {
			var labels []i18n.Label
			for _, suggestion := range suggestions(auth.User[U](ctx)) {
				labels = append(labels, i18n.LabelOf(suggestion))
			}
			return labels
		}
		a.settings.SuggestionsUser = reflect.TypeFor[U]()
	}

	return a
}

// KeyBindings sets the shortcuts that open the assistant, in place of mod+j,
// as UI SDK takes them.
func (a *Assistant) KeyBindings(bindings ...string) *Assistant {
	a.settings.KeyBindings = bindings

	return a
}

// Action lets the assistant propose A, an action that the panel's Actions
// adds or the header action of one of the panel's pages, through run-action
// with no resource, under the page's access check and the action's own:
//
//	assistant.New().Action[actions.PurgeCache]()
//
// The panel fails to boot when nothing of it runs A, or when several do.
func (a *Assistant) Action[A any]() *Assistant {
	a.settings.Actions = bind.AddActionRef(a.settings.Actions, bind.ActionRefOf(reflect.TypeFor[A]()))

	return a
}

func (a *Assistant) bindAssistant() bind.Assistant { return a.settings }
