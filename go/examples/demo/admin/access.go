package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
)

type memberAccess struct {
	Abilities map[string]string `json:"abilities"`
}

func accessPage() *halogen.RecordPage[memberAccess, models.User, models.User] {
	return panels.NewRecordPage[memberAccess, models.User](newsroom.Words.Label("staff.access")).NavigationIcon(schema.IconShieldCheck).
		Form(func(p *memberAccess) *form.Form {
			return form.New(form.NewKeyValue(&p.Abilities).Label(newsroom.Words.Label("staff.access_label")).KeyLabel(newsroom.Words.Label("staff.ability")).ValueLabel(newsroom.Words.Label("staff.their_role")).
				WithoutAdding().WithoutDeleting().WithoutEditingKeys().WithoutEditingValues())
		}).
		MountFunc(func(ctx context.Context, _ *models.User, member *models.User) (*memberAccess, error) {
			panel := panels.CurrentPanel(ctx)
			answers := map[string]string{}
			for _, ability := range panel.Abilities() {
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
				answers[ability.Subject+" · "+ability.Name] = answer
			}
			return &memberAccess{Abilities: answers}, nil
		})
}
