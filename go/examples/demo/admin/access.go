package admin

import (
	"context"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

type memberAccess struct {
	Abilities db.JSON[map[string]string] `json:"abilities"`
}

func accessPage() *halogen.RecordPage[memberAccess, models.User, models.User] {
	return panels.NewRecordPage[memberAccess, models.User](newsroom.Words.Label("staff.access")).NavigationIcon(schema.IconShieldCheck).VisibleFor(policies.ViewAccess).
		Form(func(p *memberAccess) *form.Form {
			return form.New(form.NewKeyValue(&p.Abilities).Label(newsroom.Words.Label("staff.access_label")).KeyLabel(newsroom.Words.Label("staff.ability")).ValueLabel(newsroom.Words.Label("staff.their_role")).
				WithoutAdding().WithoutDeleting().WithoutEditingKeys().WithoutEditingValues())
		}).
		MountFunc(func(ctx context.Context, _ *models.User, member *models.User) (*memberAccess, error) {
			panel := panels.CurrentPanel(ctx)
			answers := map[string]string{}
			for _, ability := range panel.Abilities(ctx) {
				allowed, err := panel.Allows(ctx, member, ability)
				if err != nil {
					return nil, err
				}
				answer := newsroom.Words.Message(ctx, "staff.depends_on_the_record")
				if allowed != nil {
					answer = newsroom.Words.Message(ctx, "staff.denied")
					if *allowed {
						answer = newsroom.Words.Message(ctx, "staff.allowed")
					}
				}
				answers[ability.Label+" · "+ability.Name] = answer
			}
			return &memberAccess{Abilities: db.JSON[map[string]string]{V: answers}}, nil
		})
}
