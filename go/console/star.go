package console

import (
	"context"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"time"

	"go.laravel.com/console"
	"go.laravel.com/process"
)

const starRepository = "halogenhq/halogen"

// offerStar asks to star Halogen's repository when gh is signed in and the
// user hasn't starred it or declined before. Nothing here fails the
// installation.
func offerStar(ctx context.Context, c *console.Console) {
	home, err := os.UserHomeDir()
	if err != nil {
		return
	}
	declined := filepath.Join(home, ".halogen", "declined-stars")
	if !shouldAskStar(ctx, declined) {
		return
	}
	yes, err := c.Confirm(ctx, "Would you like to star "+starRepository+" on GitHub?", true)
	switch {
	case err != nil:
	case !yes:
		declineStar(declined)
	case star(ctx):
		c.Successf("Starred `%s`. Thank you!", starRepository)
	default:
		c.Warnf("Couldn't star `%s`.", starRepository)
	}
}

func shouldAskStar(ctx context.Context, declined string) bool {
	data, _ := os.ReadFile(declined)

	return !slices.Contains(strings.Split(string(data), "\n"), starRepository) &&
		gh(ctx, "auth", "status") &&
		!gh(ctx, "api", "user/starred/"+starRepository)
}

func star(ctx context.Context) bool {
	return gh(ctx, "api", "--method", "PUT", "user/starred/"+starRepository)
}

func declineStar(declined string) {
	data, _ := os.ReadFile(declined)
	_ = os.MkdirAll(filepath.Dir(declined), 0o700)
	_ = os.WriteFile(declined, append(data, starRepository+"\n"...), 0o600)
}

// gh reports whether gh with args succeeds within five seconds.
func gh(ctx context.Context, args ...string) bool {
	res, err := process.Timeout(5*time.Second).Env("GH_PROMPT_DISABLED", "1").Run(ctx, "gh", args...)

	return err == nil && res.Successful()
}
