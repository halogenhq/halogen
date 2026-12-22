package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/policies"
)

type memberAccess struct {
	Abilities db.JSON[map[string]string] `json:"abilities"`
}

func accessPage() *halogen.RecordPage[memberAccess, models.User, models.User] {
	return panels.NewRecordPage[memberAccess, models.User]("Access").NavigationIcon(schema.IconShieldCheck).VisibleFor(policies.ViewAccess).
		Form(func(p *memberAccess) *form.Form {
			return form.New(form.NewKeyValue(&p.Abilities).Label("What their role may do").KeyLabel("Ability").ValueLabel("Their role").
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
				answer := lang.Get(ctx, "Depends on the record")
				if allowed != nil {
					answer = lang.Get(ctx, "Denied")
					if *allowed {
						answer = lang.Get(ctx, "Allowed")
					}
				}
				answers[ability.Label+" · "+ability.Name] = answer
			}
			return &memberAccess{Abilities: db.JSON[map[string]string]{V: answers}}, nil
		})
}
