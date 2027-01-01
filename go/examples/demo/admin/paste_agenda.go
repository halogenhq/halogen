package admin

import (
	"context"
	"strings"
	"time"

	"go.laravel.com/lang"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

// PasteAgendaInput is the running order that an organiser mailed.
type PasteAgendaInput struct {
	Lines string `json:"lines"`
}

// PasteAgenda adds slots to a meetup's agenda from its lines, a slot a line.
// The editor checks them in the form before the save writes them.
type PasteAgenda struct{}

// Definition asks for the lines.
func (PasteAgenda) Definition(d *action.Definition[models.Meetup, PasteAgendaInput]) *action.Definition[models.Meetup, PasteAgendaInput] {
	return d.Label("Paste agenda").
		Icon(schema.IconClipboardList).
		Schema(func(in *PasteAgendaInput) []form.Component {
			return []form.Component{
				form.NewTextarea(&in.Lines).
					Label("Agenda").
					HelperText("One slot a line, as in 18:30 Doors open").
					Required().
					MaxLength(5000).
					Rows(8),
			}
		}).
		ModalSubmitActionLabel("Add slots")
}

// Authorize admits the editors, who set the programme.
func (PasteAgenda) Authorize(ctx context.Context, user *models.User, _ *models.Meetup) error {
	return policies.CreateAgendaItem()(ctx, user)
}

// Handle adds a slot for each line, and none where a line has no time.
func (PasteAgenda) Handle(ctx context.Context, state *form.State, m *models.Meetup, _ *models.User, input PasteAgendaInput) (*action.Result, error) {
	for line := range strings.Lines(input.Lines) {
		words := strings.Fields(line)
		if len(words) == 0 {
			continue
		}
		at, err := time.Parse("15:04", words[0])
		if err != nil || len(words) == 1 {
			return nil, refusedLines(lang.Get(ctx, "Start each line with a time, as in 18:30 Doors open"))
		}
		slot, ok := state.AddItem(&m.AgendaItems)
		if !ok {
			return nil, refusedLines(lang.Get(ctx, "The agenda has no room for all these slots"))
		}
		state.Set(&slot.Title, strings.Join(words[1:], " "))
		state.Set(&slot.StartsAt, at.Format(time.TimeOnly))
	}

	return action.None(), nil
}

// refusedLines shows message under the modal's field.
func refusedLines(message string) error {
	return &web.InputError{Fields: validation.Errors{{Field: "lines", Messages: []string{message}}}}
}
