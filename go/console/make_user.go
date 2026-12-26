package console

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/console"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
)

// makeUserCommand is make:halogen-user, which creates a user of type U who logs in
// to the panels: it fills the user's name, email and password columns from
// its flags, or asks for them, and hashes the password as the application
// hashes them. The columns that a panel's access ability may read, such as
// role or is_admin, are flags too.
type makeUserCommand[U auth.Authenticatable] struct {
	user  newUser
	force bool
}

type newUser struct {
	name, email, password string
	verified              bool
	granting              []*grantingColumn
}

// A grantingColumn is a column of an enum type of the user's package, such as
// a role, which the command asks for, or a flag whose name starts with is_, such as is_admin.
type grantingColumn struct {
	column string
	index  []int
	value  string
	flag   bool
	isFlag bool
}

// Name returns the command's name.
func (*makeUserCommand[U]) Name() string { return "make:halogen-user" }

// Description returns the command's summary.
func (*makeUserCommand[U]) Description() string {
	return "Create a user who logs in to the admin panel"
}

// Flags declares --name, --email, --password, --verified and --force, and
// one for each column that decides what the user may do.
func (m *makeUserCommand[U]) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.user.name, "name", "", "The user's name")
	flags.StringVar(&m.user.email, "email", "", "The email address that the user logs in with")
	flags.StringVar(&m.user.password, "password", "", "The user's password; without it, the command asks for it and hides what you type")
	flags.BoolVar(&m.user.verified, "verified", false, "Mark the user's email address as verified")
	flags.BoolVar(&m.force, "force", false, "Create the user even when no panel lets them in")
	m.user.granting = grantingColumns(reflect.TypeFor[U]())
	for _, granting := range m.user.granting {
		name := strings.ReplaceAll(granting.column, "_", "-")
		if flags.Lookup(name) != nil {
			continue
		}
		if granting.isFlag {
			flags.BoolVar(&granting.flag, name, false, "Set the user's "+granting.column)
		} else {
			flags.StringVar(&granting.value, name, "", "The user's "+granting.words())
		}
	}
}

func grantingColumns(user reflect.Type) []*grantingColumn {
	var columns []*grantingColumn
	for _, field := range db.Fields(user) {
		of := user.FieldByIndex(field.Index).Type
		granting := &grantingColumn{column: field.Column, index: field.Index}
		switch {
		case of.Kind() == reflect.String && of.PkgPath() == user.PkgPath():
		case of.Kind() == reflect.Bool && strings.HasPrefix(field.Column, "is_"):
			granting.isFlag = true
		default:
			continue
		}
		columns = append(columns, granting)
	}

	return columns
}

func (g *grantingColumn) words() string {
	return strings.ReplaceAll(g.column, "_", " ")
}

// Run creates the user, unless no panel would let them in.
func (m *makeUserCommand[U]) Run(ctx context.Context, c *console.Console) error {
	user := new(U)
	table := bind.TableOf(reflect.TypeFor[U]())
	if has, err := schema.HasTable(ctx, table); err != nil {
		return err
	} else if !has {
		c.Errorf("The database has no %s table. Run laravel migrate first.", table)
		return console.Exit(1)
	}
	values, err := m.user.values(ctx, c, reflect.ValueOf(user).Elem())
	if err != nil {
		return err
	}
	var opens panel
	err = db.Transaction(ctx, func(ctx context.Context) error {
		if err := model.Create(ctx, user); err != nil || m.force {
			return err
		}
		// The panel's access ability may read the user from the database, so it
		// answers before the commit.
		var err error
		if opens, err = admitting(ctx, any(user).(auth.Authenticatable)); err != nil || opens != nil {
			return err
		}

		return errors.New("no panel lets this user in, so the user wasn't created: a panel's access ability decides, such as policies.ViewPanel. Pass what it reads, or --force to create the user anyway")
	})
	if err != nil {
		return err
	}
	if m.force {
		// The user is created whatever an ability fails on.
		opens, _ = admitting(ctx, any(user).(auth.Authenticatable))
	}
	message := fmt.Sprintf("User %s created.", values["email"])
	if opens != nil {
		message += " Log in at " + opens.URL(ctx)
	}
	c.Success(message)

	return nil
}

// admitting returns the first panel that lets the user in, or nil.
func admitting(ctx context.Context, user auth.Authenticatable) (panel, error) {
	for _, panel := range panelsOf(ctx) {
		if admitted, err := panel.Admits(ctx, user); err != nil {
			return nil, err
		} else if admitted {
			return panel, nil
		}
	}

	return nil, nil
}

func (u *newUser) values(ctx context.Context, c *console.Console, record reflect.Value) (map[string]any, error) {
	columns := map[string][]int{}
	for _, field := range db.Fields(record.Type()) {
		columns[field.Column] = field.Index
	}
	for _, column := range []string{"email", "password"} {
		if columns[column] == nil {
			return nil, fmt.Errorf("%s has no %s column, which make:halogen-user fills", record.Type(), column)
		}
	}
	prompts := []struct {
		answer   *string
		question string
		secret   bool
		asked    bool
	}{
		{&u.name, "What is the user's name?", false, columns["name"] != nil},
		{&u.email, "What is the user's email address?", false, true},
		{&u.password, "What is the user's password?", true, true},
	}
	for _, prompt := range prompts {
		if !prompt.asked || *prompt.answer != "" {
			continue
		}
		ask := c.Ask
		if prompt.secret {
			ask = c.Secret
		}
		answer, err := ask(ctx, prompt.question, console.Required())
		if err != nil {
			return nil, err
		}
		*prompt.answer = answer
	}
	for _, granting := range u.granting {
		if granting.isFlag || granting.value != "" {
			continue
		}
		answer, err := c.Ask(ctx, "What is the user's "+granting.words()+"?", console.Required())
		if err != nil {
			return nil, err
		}
		granting.value = answer
	}
	if err := u.validate(ctx, record.Type()); err != nil {
		return nil, err
	}
	hashed, err := hash.Make(ctx, u.password)
	if err != nil {
		return nil, err
	}

	values := map[string]any{"email": u.email, "password": hashed}
	if columns["name"] != nil {
		values["name"] = u.name
	}
	if u.verified {
		if columns["email_verified_at"] == nil {
			return nil, errors.New("the user has no email_verified_at column, which --verified sets")
		}
		values["email_verified_at"] = time.Now()
	}
	for column, value := range values {
		if err := set(record.FieldByIndex(columns[column]), value); err != nil {
			return nil, fmt.Errorf("the user's %s column: %w", column, err)
		}
	}
	for _, granting := range u.granting {
		field := record.FieldByIndex(granting.index)
		if granting.isFlag {
			field.SetBool(granting.flag)
		} else {
			field.SetString(granting.value)
		}
	}

	return values, nil
}

// The email rule of the panel's forms, and the application's password rule, which the panel's password reset enforces.
func (u *newUser) validate(ctx context.Context, user reflect.Type) error {
	input := struct {
		Email    string `json:"email"`
		Password string `json:"password"`
	}{u.email, u.password}
	invalid, err := validation.Validate(ctx, &input, validate.Worded(
		rule.Field(&input.Email, rule.Required, rule.Email, rule.Unique(bind.TableOf(user), "email")),
		rule.Field(&input.Password, rule.Required, rule.Password),
	)...)
	if err != nil {
		return err
	}
	var messages []string
	for _, said := range invalid.All() {
		messages = append(messages, said...)
	}
	if len(messages) > 0 {
		return errors.New(strings.Join(messages, "\n"))
	}

	return nil
}

func set(field reflect.Value, value any) error {
	v := reflect.ValueOf(value)
	if field.Kind() == reflect.Pointer && v.Type().AssignableTo(field.Type().Elem()) {
		pointer := reflect.New(field.Type().Elem())
		pointer.Elem().Set(v)
		field.Set(pointer)
		return nil
	}
	if !v.Type().AssignableTo(field.Type()) {
		return fmt.Errorf("it is of type %s, which a value of type %s can't fill", field.Type(), v.Type())
	}
	field.Set(v)

	return nil
}
