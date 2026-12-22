package console

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"regexp"

	"go.laravel.com/cache"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/internal/maintenance"
)

// downCommand is halogen:down, which puts every panel of the application in
// maintenance mode: each answers 503 Service Unavailable with its maintenance
// page until halogen:up, and its readiness route fails. The mode is a marker
// in the default cache store, which the web servers must share with the
// command.
type downCommand struct {
	secret         string
	withSecret     bool
	retry, refresh int
}

// Name returns the command's name.
func (*downCommand) Name() string { return "halogen:down" }

// Description returns the command's summary.
func (*downCommand) Description() string {
	return "Put the application's panels in maintenance mode"
}

// Flags declares --secret, --with-secret, --retry and --refresh.
func (d *downCommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&d.secret, "secret", "", "The secret whose URL under a panel's path, such as /admin/{secret}, lets the browser that opens it through for 12 hours: letters, digits, - and _")
	flags.BoolVar(&d.withSecret, "with-secret", false, "Generate the secret and print its URL")
	flags.IntVar(&d.retry, "retry", 0, "The seconds that the Retry-After header tells clients to wait")
	flags.IntVar(&d.refresh, "refresh", 0, "The seconds after which a browser reloads the maintenance page")
}

var urlSegment = regexp.MustCompile(`^[A-Za-z0-9_-]+$`)

// Run starts the maintenance mode, and prints the secret's URL.
func (d *downCommand) Run(ctx context.Context, c *console.Console) error {
	switch cache.From(ctx).Store().(type) {
	case *cache.MemoryStore, cache.DiscardStore, *cache.DiscardStore:
		return fmt.Errorf("the default cache store, `%s`, keeps nothing that the web servers read: set `CACHE_STORE` to a store that they share, such as `database` or `redis`", config.From(ctx).Cache.Store)
	}
	switch {
	case d.secret != "" && d.withSecret:
		return console.Usagef("--secret and --with-secret can't be used together")
	case d.secret != "" && !urlSegment.MatchString(d.secret):
		return errors.New("the secret goes in a URL: use letters, digits, `-` and `_` alone")
	case d.retry < 0 || d.refresh < 0:
		return console.Usagef("--retry and --refresh take a number of seconds")
	}
	if d.withSecret {
		d.secret = str.Random(32)
	}
	if err := maintenance.Start(ctx, maintenance.New(d.secret, d.retry, d.refresh)); err != nil {
		return err
	}
	c.Successf("The panels are in maintenance mode.")
	if d.secret != "" {
		c.Linef("Open `{panel}/%s`, such as `/admin/%[1]s`, to work in a panel until `halogen:up`.", d.secret)
	}

	return nil
}

// upCommand is halogen:up, which brings the panels out of the maintenance
// mode that halogen:down started.
type upCommand struct{}

// Name returns the command's name.
func (*upCommand) Name() string { return "halogen:up" }

// Description returns the command's summary.
func (*upCommand) Description() string {
	return "Bring the application's panels out of maintenance mode"
}

// Run stops the maintenance mode.
func (*upCommand) Run(ctx context.Context, c *console.Console) error {
	stopped, err := maintenance.Stop(ctx)
	if err != nil {
		return err
	}
	if stopped {
		c.Successf("The panels are live.")
	} else {
		c.Infof("The panels weren't in maintenance mode.")
	}

	return nil
}
