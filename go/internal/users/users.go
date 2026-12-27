// Package users is the seam between a panel's engine, which is compiled
// once, and the type U of its users. A user crosses it as an
// auth.Authenticatable that holds a *U, nil for a guest, and only this
// package turns one into the other.
package users

import (
	"context"
	"errors"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/rows"
)

// As returns the *U that user holds, nil for a guest. It panics on a user of
// another type, which is no guest.
func As[U any](user auth.Authenticatable) *U {
	if user == nil {
		return nil
	}

	return any(user).(*U)
}

// Held returns user as the engine holds it: a nil *U is no user.
func Held[U any](user *U) auth.Authenticatable {
	if user == nil {
		return nil
	}

	return any(user).(auth.Authenticatable)
}

// HeldAll returns each user as the engine holds it.
func HeldAll[U any](found []U) []auth.Authenticatable {
	held := make([]auth.Authenticatable, len(found))
	for i := range found {
		held[i] = Held(&found[i])
	}

	return held
}

// Check asks an ability of the user that ctx carries.
type Check func(ctx context.Context) error

// Allows reports whether the user on ctx may, as auth.Can does, which
// everyone may without a check.
func (c Check) Allows(ctx context.Context) (bool, error) {
	if c == nil {
		return true, nil
	}
	err := c(ctx)
	if _, denied := errors.AsType[*auth.Denial](err); denied {
		return false, nil
	}

	return err == nil, err
}

// ReadOf returns what calls read with the request's user, nil without it.
func ReadOf[U, V any](read func(ctx context.Context, user *U) (V, error)) func(ctx context.Context) (V, error) {
	if read == nil {
		return nil
	}

	return func(ctx context.Context) (V, error) { return read(ctx, auth.User[U](ctx)) }
}

// Users is the source of a panel's users: what the engine asks of their type,
// whose logins go through the auth.Users that the application registers.
type Users interface {
	Type() reflect.Type
	// New returns a user without values, whose type says what it can do.
	New() auth.Authenticatable
	// Value returns user as the U that Laravel's notifications name as their
	// recipient.
	Value(user auth.Authenticatable) auth.Authenticatable
	// Current returns the user of ctx, nil for a guest.
	Current(ctx context.Context) auth.Authenticatable
	// With returns ctx with user as its user.
	With(ctx context.Context, user auth.Authenticatable) context.Context
	// Find returns the user with the key id, or nil.
	Find(ctx context.Context, id string) (auth.Authenticatable, error)
	// MarkEmailAsVerified saves that the user verified their email address.
	MarkEmailAsVerified(ctx context.Context, user auth.Authenticatable) error
	// FindByEmail returns the user whose email address is email, or nil.
	FindByEmail(ctx context.Context, email string) (auth.Authenticatable, error)
	// Rows returns a query over the users.
	Rows() rows.Rows

	// Session returns the guard of the panel's routes, whose remember cookie
	// lasts as long as that of the application's own guard in stack.
	Session(username string, stack web.Stack) web.Middleware
	// IsOnlyTypeOf reports whether no guard in stack logs in users of another
	// type.
	IsOnlyTypeOf(stack web.Stack) bool
	Validate(r *web.Request, login, password string) (auth.Authenticatable, error)
	// Login asks for nothing more. LoginWithTwoFactor returns
	// auth.ErrTwoFactorRequired for a user with Laravel's own second factor.
	Login(r *web.Request, user auth.Authenticatable, remember bool) error
	LoginWithTwoFactor(r *web.Request, user auth.Authenticatable, remember bool) error
	// LoginFailed, Registered and EmailVerified return Laravel's events,
	// which hold a *U, a U and a U.
	LoginFailed(user auth.Authenticatable, login string) any
	Registered(user auth.Authenticatable) any
	EmailVerified(user auth.Authenticatable) any

	SendResetLink(r *web.Request, email string, send func(ctx context.Context, user auth.Authenticatable, link string) error) error
	ValidateResetToken(r *web.Request, email, token string) (auth.Authenticatable, error)
	ResetPassword(r *web.Request, email, token, password string) (auth.Authenticatable, error)

	// Private and Presence authorize a channel of the users.
	Private(channels *routing.Channels, name string, allows func(r *web.Request, user auth.Authenticatable) (bool, error))
	Presence(channels *routing.Channels, name string, member func(r *web.Request, user auth.Authenticatable) (*broadcast.Member, error))
}

// Of returns the seam over U.
func Of[U auth.Authenticatable]() Users {
	return of[U]{}
}

type of[U auth.Authenticatable] struct{}

func (of[U]) Type() reflect.Type {
	return reflect.TypeFor[U]()
}

func (of[U]) New() auth.Authenticatable {
	return Held(new(U))
}

func (of[U]) Value(user auth.Authenticatable) auth.Authenticatable {
	return *As[U](user)
}

func (of[U]) Current(ctx context.Context) auth.Authenticatable {
	return Held(auth.User[U](ctx))
}

func (of[U]) With(ctx context.Context, user auth.Authenticatable) context.Context {
	return auth.WithUser(ctx, As[U](user))
}

func (of[U]) Find(ctx context.Context, id string) (auth.Authenticatable, error) {
	user, err := (auth.ModelUsers[U]{}).Find(ctx, id)

	return Held(user), err
}

func (of[U]) MarkEmailAsVerified(ctx context.Context, user auth.Authenticatable) error {
	return (auth.ModelUsers[U]{}).MarkEmailAsVerified(ctx, As[U](user))
}

func (of[U]) FindByEmail(ctx context.Context, email string) (auth.Authenticatable, error) {
	user, err := (auth.ModelUsers[U]{}).FindByEmail(ctx, email)

	return Held(user), err
}

func (of[U]) Rows() rows.Rows {
	return rows.Of(model.Query[U]())
}

func (of[U]) Session(username string, stack web.Stack) web.Middleware {
	session := auth.Session[U]{Username: username}
	for _, part := range stack {
		switch part := part.(type) {
		case auth.Session[U]:
			session.RememberFor = part.RememberFor

			return session
		case *auth.Session[U]:
			session.RememberFor = part.RememberFor

			return session
		}
	}

	return session
}

func (of[U]) IsOnlyTypeOf(stack web.Stack) bool {
	return !slices.ContainsFunc(stack, func(part web.Middleware) bool {
		kind := reflect.TypeOf(part)
		if kind.Kind() == reflect.Pointer {
			kind = kind.Elem()
		}
		own := reflect.TypeFor[auth.Session[U]]()

		return kind.PkgPath() == own.PkgPath() && strings.HasPrefix(kind.Name(), "Session[") && kind != own
	})
}

func (of[U]) Validate(r *web.Request, login, password string) (auth.Authenticatable, error) {
	user, err := auth.Validate[U](r, login, password)

	return Held(user), err
}

func (of[U]) Login(r *web.Request, user auth.Authenticatable, remember bool) error {
	return auth.Login(r, As[U](user), remember)
}

func (of[U]) LoginWithTwoFactor(r *web.Request, user auth.Authenticatable, remember bool) error {
	return auth.LoginWithTwoFactor(r, As[U](user), remember)
}

func (of[U]) LoginFailed(user auth.Authenticatable, login string) any {
	return auth.LoginFailed[U]{User: As[U](user), Login: login}
}

func (of[U]) Registered(user auth.Authenticatable) any {
	return auth.Registered[U]{User: *As[U](user)}
}

func (of[U]) EmailVerified(user auth.Authenticatable) any {
	return auth.EmailVerified[U]{User: *As[U](user)}
}

func (of[U]) SendResetLink(r *web.Request, email string, send func(ctx context.Context, user auth.Authenticatable, link string) error) error {
	return auth.SendResetLinkWith(r, email, func(ctx context.Context, user *U, link string) error { return send(ctx, Held(user), link) })
}

func (of[U]) ValidateResetToken(r *web.Request, email, token string) (auth.Authenticatable, error) {
	user, err := auth.ValidateResetToken[U](r, email, token)

	return Held(user), err
}

func (of[U]) ResetPassword(r *web.Request, email, token, password string) (auth.Authenticatable, error) {
	user, err := auth.ResetPassword[U](r, email, token, password)

	return Held(user), err
}

func (of[U]) Private(channels *routing.Channels, name string, allows func(r *web.Request, user auth.Authenticatable) (bool, error)) {
	channels.Private(name, func(r *web.Request, user *U) (bool, error) { return allows(r, Held(user)) })
}

func (of[U]) Presence(channels *routing.Channels, name string, member func(r *web.Request, user auth.Authenticatable) (*broadcast.Member, error)) {
	channels.Presence(name, func(r *web.Request, user *U) (*broadcast.Member, error) { return member(r, Held(user)) })
}
