package admin

import (
	"context"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/models"
)

type memberAccess struct {
	Abilities db.JSON[map[string]string] `json:"abilities"`
}

func accessPage() *halogen.RecordPage[memberAccess, models.User, models.User] {
	return halogen.NewRecordPage[memberAccess, models.User, models.User]("Access").NavigationIcon(schema.IconShieldCheck).
		Form(func(p *memberAccess) *form.Form {
			return form.New(form.NewKeyValue(&p.Abilities).Label("What their role may do").KeyLabel("Ability").ValueLabel("Their role").WithoutAdding().WithoutDeleting().WithoutEditingKeys().WithoutEditingValues())
		}).
		MountFunc(func(ctx context.Context, _ *models.User, member *models.User) (*memberAccess, error) {
			panel := halogen.CurrentPanel[models.User](ctx)
			answers := map[string]string{}
			for _, ability := range panel.Abilities() {
				allowed, err := panel.Allows(ctx, member, ability)
				if err != nil {
					return nil, err
				}
				answer := "Depends on the record"
				if allowed != nil {
					answer = "Denied"
					if *allowed {
						answer = "Allowed"
					}
				}
				answers[ability.Subject+" · "+ability.Name] = answer
			}
			return &memberAccess{Abilities: db.JSON[map[string]string]{V: answers}}, nil
		})
}
