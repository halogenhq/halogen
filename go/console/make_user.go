package console

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"net/mail"
	"reflect"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/console"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/model"
)

// MakeUser is make:halogen-user, which creates a user of type U who logs in
// to the panels: it fills the user's name, email and password columns from
// its flags, or asks for them, and hashes the password as the application
// hashes them.
type MakeUser[U auth.Authenticatable] struct {
	user newUser
}

// newUser is what make:halogen-user writes of the user.
type newUser struct {
	name, email, password string
	verified              bool
}

// Name returns the command's name.
func (*MakeUser[U]) Name() string { return "make:halogen-user" }

// Description returns the command's summary.
func (*MakeUser[U]) Description() string { return "Create a user who logs in to the admin panel" }

// Flags declares --name, --email, --password and --verified.
func (m *MakeUser[U]) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.user.name, "name", "", "The user's name")
	flags.StringVar(&m.user.email, "email", "", "The email address that the user logs in with")
	flags.StringVar(&m.user.password, "password", "", "The user's password; without it, the command asks for it and hides what you type")
	flags.BoolVar(&m.user.verified, "verified", false, "Mark the user's email address as verified")
}

// Run creates the user.
func (m *MakeUser[U]) Run(ctx context.Context, c *console.Console) error {
	user := new(U)
	values, err := m.user.values(ctx, c, reflect.ValueOf(user).Elem())
	if err != nil {
		return err
	}
	if err := model.Create(ctx, user); err != nil {
		return err
	}
	c.Successf("Created the user who logs in with %s.", values["email"])

	return nil
}

// values asks for what the flags leave out, and sets the user's columns of
// record from it, the password hashed.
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
	if _, err := mail.ParseAddress(u.email); err != nil {
		return nil, console.Usagef("%q isn't an email address", u.email)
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

	return values, nil
}

// set sets field, a column of the user, to value, through a pointer for a
// nullable column.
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
