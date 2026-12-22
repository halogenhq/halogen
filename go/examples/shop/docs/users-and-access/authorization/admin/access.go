package admin

//#region users-and-access/authorization/3
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"

	"shop/models"
)

// AccessReport gives one line for each ability that the panel checks, with
// what it allows member.
func AccessReport(ctx context.Context, panel *halogen.Panel[models.User], member *models.User) ([]string, error) {
	var lines []string
	for _, ability := range panel.Abilities(ctx) {
		allowed, err := panel.Allows(ctx, member, ability)
		if err != nil {
			return nil, err
		}
		answer := "depends on the record"
		switch {
		case allowed == nil:
		case *allowed:
			answer = "allowed"
		default:
			answer = "denied"
		}
		lines = append(lines, fmt.Sprintf("%s: %s %s", ability.Label, ability.Name, answer))
	}

	return lines, nil
}

//#endregion users-and-access/authorization/3
