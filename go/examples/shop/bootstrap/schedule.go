package bootstrap

//#region reference/commands/19
//#region test-and-deploy/workers/6
import (
	"context"

	"go.laravel.com/schedule"
)

// Schedule recovers the workflows' stranded runs every five minutes and
// prunes their finished runs daily. Each panel prunes its own files every
// hour.
func Schedule(_ context.Context, s *schedule.Schedule) {
	s.Command("workflow:recover").EveryFiveMinutes()
	s.Command("workflow:prune").Daily()
}

//#endregion test-and-deploy/workers/6
//#endregion reference/commands/19
