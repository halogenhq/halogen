package console

import (
	"context"
	"flag"
	"fmt"
	"reflect"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/console"
)

// forgetUserCommand is halogen:forget-user, which erases a user from the
// tables that the panels keep, as halogen.ForgetUser does. The user's own row
// stays.
type forgetUserCommand struct{ panel string }

// Name returns the command's name.
func (*forgetUserCommand) Name() string { return "halogen:forget-user" }

// Description returns the command's summary.
func (*forgetUserCommand) Description() string {
	return "Erase a user from the tables that the panels keep, before you delete them"
}

// Arguments declares the user's ID.
func (*forgetUserCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "ID", Description: "The user's ID, as the users' table holds it", Required: true}}
}

// Flags declares --panel, which says whose ID it is when the panels have
// users of several types.
func (f *forgetUserCommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&f.panel, "panel", "", "The ID of a panel that the user logs in to, such as admin, when the panels have users of several types")
}

// Run forgets the user and prints how many rows it changed in each store.
func (f *forgetUserCommand) Run(ctx context.Context, c *console.Console) error {
	var chosen panel
	var ids []string
	types := map[reflect.Type]bool{}
	for _, panel := range panelsOf(ctx) {
		if f.panel != "" && panel.ID() != f.panel {
			continue
		}
		chosen = panel
		ids = append(ids, panel.ID())
		types[panel.UserType()] = true
	}
	switch {
	case chosen == nil && f.panel != "":
		return console.Usagef("no panel has the ID %s", f.panel)
	case chosen == nil:
		return console.Usagef("no panel keeps a user: list the application's panels among its packages in bootstrap/app.go")
	case len(types) > 1:
		return console.Usagef("the panels %s don't share their users: name one that the user logs in to with --panel", strings.Join(ids, ", "))
	}
	forgotten, err := chosen.ForgetUser(ctx, c.Args[0])
	if err != nil {
		return err
	}
	isComplete := true
	for _, store := range forgotten {
		if store.IsSkipped {
			isComplete = false
			c.Errorf("%s: the application's store isn't a halogen.UserForgetter, so clear it yourself.", store.Store)
			continue
		}
		c.Line(fmt.Sprintf("%s: %d", store.Store, store.Rows))
	}
	if !isComplete {
		return console.Exit(1)
	}
	c.Successf("The user is erased from the panels' tables. Entries about them in the activity log, names in text and your own tables are yours to check.")

	return nil
}
