package halogen

import (
	"fmt"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

const (
	// The most suggestions that an empty conversation shows.
	maxSuggestions = 4
	// The most steps that MaxSteps allows.
	mostSteps = 50
)

func (p *panel) assistantProblems() []error {
	var problems []error
	problem := func(format string, values ...any) {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: "+format, append([]any{p.id}, values...)...))
	}
	settings := p.ai.assistant
	switch {
	case settings == nil && p.ai.screens != nil:
		problem("it keeps the screens that its assistant composes, and has no assistant: add Assistant(assistant.New()), or drop Screens")
	case settings == nil:
		return nil
	}
	if p.ai.conversations == nil {
		problem("its assistant keeps each user's conversations, and the panel keeps none: add Conversations, with the tables that halogen:install --assistant writes")
	}
	bound, widgetProblems := bindWidgets(settings.Widgets, bind.WidgetTarget{User: p.users.Type(), OwnFilters: true}, "assistant's widget")
	p.ai.widgets = bound
	problems = append(append(problems, widgetProblems...), hiddenByDefaultProblems(bound, "a dashboard")...)
	if settings.ShareScreens != nil && p.ai.screens == nil {
		problem("its assistant's ShareScreensFor shares the saved screens, and the panel keeps none: add Screens, with the table that halogen:install --assistant writes")
	}
	if users := p.users.Type(); settings.ShareScreensUser != nil && settings.ShareScreensUser != users {
		problem("its assistant's ShareScreensFor takes an ability of %s, and the panel's users are %s: pass one of the panel's policies", settings.ShareScreensUser, users)
	}
	if err := settings.VisibleFor.Problem("its assistant's VisibleFor"); err != nil {
		problem("%w", err)
	}
	if err := settings.ShareScreens.Problem("its assistant's ShareScreensFor"); err != nil {
		problem("%w", err)
	}
	if len(settings.Suggestions) > maxSuggestions {
		problem("its assistant offers %d suggestions, and an empty conversation shows %d at most: keep the questions that matter most", len(settings.Suggestions), maxSuggestions)
	}
	if settings.MaxSteps < 1 || settings.MaxSteps > mostSteps {
		problem("its assistant takes %d steps at most, and a run takes from 1 to %d", settings.MaxSteps, mostSteps)
	}
	if budget := settings.DailyTokenBudget; budget != nil && *budget < 1 {
		problem("its assistant's daily token budget is %d, which no message fits: raise it", *budget)
	}
	if users := p.users.Type(); settings.User != nil && settings.User != users {
		problem("its assistant's VisibleFor takes an ability of %s, and the panel's users are %s: pass one of the panel's policies", settings.User, users)
	}
	if users := p.users.Type(); settings.SuggestionsUser != nil && settings.SuggestionsUser != users {
		problem("its assistant's SuggestionsFunc takes %s, and the panel's users are %s: take the panel's user", settings.SuggestionsUser, users)
	}
	if users := p.users.Type(); settings.ProviderUser != nil && settings.ProviderUser != users {
		problem("its assistant's ProviderFunc takes %s, and the panel's users are %s: take the panel's user", settings.ProviderUser, users)
	}

	return problems
}

// assistantProp is what the pages tell a user who may open the assistant, whose conversations answer under path, the
// panel's or its tenant's: nothing where its routes answer 404, as without a provider or while impersonating.
func (p *panel) assistantProp(r *web.Request, path string) *schema.AssistantPanel {
	if p.assistantServes(r) != nil {
		return nil
	}
	settings := p.ai.assistant
	shown := &schema.AssistantPanel{ConversationsURL: path + "/assistant/conversations"}
	if p.ai.screens != nil {
		shown.ScreensURL = new(path + "/screens")
		shown.CanShareScreens = p.canShareScreens(r)
	}
	if settings.Description != nil {
		shown.Description = new(settings.Description.Message(r))
	}
	suggestions := settings.Suggestions
	if settings.SuggestionsFunc != nil {
		suggestions = settings.SuggestionsFunc(r)
	}
	for _, suggestion := range suggestions[:min(len(suggestions), maxSuggestions)] {
		shown.Suggestions = append(shown.Suggestions, suggestion.Message(r))
	}
	if len(settings.KeyBindings) > 0 {
		shown.KeyBindings = new(strings.Join(settings.KeyBindings, " "))
	}

	return shown
}
