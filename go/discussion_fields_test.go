package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/discussions"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type memo struct {
	ID    int64  `json:"id"`
	Title string `json:"title"`
	Body  string `json:"body"`
}

func asking(access func(p *memo) *ai.Access, change func(resource *halogen.Resource[memo, user])) *halogen.Panel[user] {
	resource := panels.NewResource[memo]().
		Policy(open[memo]()).
		Discussions().
		Form(func(p *memo) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
		Table(func(p *memo) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		AI(access)
	if change != nil {
		change(resource)
	}

	return halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		DatabaseNotifications(databasenotifications.New("notifications")).
		Discussions(discussions.New[user]("halogen_discussion_messages")).
		Resources(resource)
}

func TestDiscussionFieldsNeedADiscussionAndAnAssistant(t *testing.T) {
	none := func(*memo) *ai.Access { return ai.NewReadAccess().DiscussionFields() }
	message := boot(t, asking(none, nil))
	if want := "the admin panel's memos resource lets people ask the assistant in a discussion, an assistant that the panel lacks: add Assistant to the panel, or drop DiscussionFields"; !strings.Contains(message, want) {
		t.Errorf("the boot fails with %s, without %q", message, want)
	}
	plain := panels.NewResource[memo]().
		Policy(open[memo]()).
		Form(func(p *memo) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
		Table(func(p *memo) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		AI(none)
	message = boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Resources(plain))
	if want := "lets people ask the assistant in a discussion that no record has: add Discussions to the resource, or drop DiscussionFields"; !strings.Contains(message, want) {
		t.Errorf("the boot fails with %s, without %q", message, want)
	}
}

// The assistant says a field's value to every reader of the discussion, so each of them has to see the field already.
func TestDiscussionFieldsNameWhatEveryReaderSees(t *testing.T) {
	body := func(p *memo) *ai.Access { return ai.NewReadAccess().DiscussionFields(&p.Body) }
	inForm := func(fields func(p *memo) []form.Component) func(*halogen.Resource[memo, user]) {
		return func(resource *halogen.Resource[memo, user]) {
			resource.Form(func(p *memo) *form.Form { return form.New(append(fields(p), form.NewTextInput(&p.Title))...) })
		}
	}
	rule := "and a rule hides it from some of those who read the discussion: drop the rule, or the name"
	for name, tt := range map[string]struct {
		access func(p *memo) *ai.Access
		change func(resource *halogen.Resource[memo, user])
		want   string
	}{
		"a field on no page": {body, nil, "names body, and the View page doesn't show it to those who read the discussion there"},
		"a field of the form alone": {body, func(resource *halogen.Resource[memo, user]) {
			inForm(func(p *memo) []form.Component { return []form.Component{form.NewTextInput(&p.Body)} })(resource)
			resource.Infolist(func(p *memo) *infolist.Infolist { return infolist.New(infolist.NewTextEntry(&p.Title)) })
		}, "names body, and the View page doesn't show it to those who read the discussion there"},
		"an entry of the View page alone": {body, func(resource *halogen.Resource[memo, user]) {
			resource.Infolist(func(p *memo) *infolist.Infolist { return infolist.New(infolist.NewTextEntry(&p.Body)) })
		}, "names body, and the edit page doesn't show it to those who read the discussion there"},
		"a field that an edit hides": {body, inForm(func(p *memo) []form.Component {
			return []form.Component{form.NewTextInput(&p.Body).HiddenOn(schema.OperationEdit)}
		}), "names body, and the edit page doesn't show it to those who read the discussion there"},
		"a hidden field": {body, inForm(func(p *memo) []form.Component { return []form.Component{form.NewHidden(&p.Body)} }), "names body, and the View page doesn't show it to those who read the discussion there"},
		"a withheld field": {func(p *memo) *ai.Access { return ai.NewReadAccess().WithoutFields(&p.Body).DiscussionFields(&p.Body) },
			inForm(func(p *memo) []form.Component { return []form.Component{form.NewTextInput(&p.Body)} }), "names body, and so does its WithoutFields: keep one of the two"},
		"a password": {body, inForm(func(p *memo) []form.Component { return []form.Component{form.NewTextInput(&p.Body).Password()} }),
			"names body, which takes no file, no password, no list of items and no related record"},
		"visibleWhen": {body, inForm(func(p *memo) []form.Component {
			return []form.Component{form.NewTextInput(&p.Body).VisibleWhen(form.Field(&p.Title).Eq("draft"))}
		}), rule},
		"a section with hiddenWhen": {body, inForm(func(p *memo) []form.Component {
			return []form.Component{form.NewSection("Desk").Schema(form.NewTextInput(&p.Body)).HiddenWhen(form.Field(&p.Title).Eq("draft"))}
		}), rule},
	} {
		t.Run(name, func(t *testing.T) {
			message := boot(t, asking(tt.access, tt.change).
				Conversations(assistant.NewConversations("halogen_conversations")).Assistant(assistant.New()))
			if !strings.Contains(message, tt.want) {
				t.Errorf("the boot fails with %s, without %q", message, tt.want)
			}
		})
	}
}
