package halogen

import (
	"context"
	"errors"
	"fmt"
	"log/slog"
	"net/http"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// What the confirm page returns to the profile with, which opens the dialog again.
const deleteAccountQuery = "delete_account=1"

type accountDeletion struct {
	// ability decides who may, nil for everyone.
	ability *users.Named
	// delete deletes the user's row once the host's hook has run.
	delete func(ctx context.Context, user auth.Authenticatable) error
	// hook is the host's OnAccountDeletion, nil without one.
	hook func(ctx context.Context, user auth.Authenticatable) error
}

// AccountDeletion lets every user delete their own account from the
// Profile, whose section asks them to confirm it's them, as
// PasswordConfirmation does, before it deletes anything.
// AccountDeletionFor lets a policy decide who may.
func (p *Panel[U]) AccountDeletion() *Panel[U] {
	return p.deletesAccounts(nil)
}

// AccountDeletionFor lets the users whom ability allows delete their own
// account from the Profile, such as policies.DeleteOwnAccount: the section
// shows a denial's reason in place of its button, and a DELETE that it
// refuses answers 403 with that reason. A user who acts as another may not.
//
// The section's DELETE {profile} asks for a recent confirmation, then, in
// one database transaction, dispatches accounts.AccountDeleted, runs the
// OnAccountDeletion hook and deletes the user with model.Delete. It then
// logs the user out of this device and leads to the login page. The user's
// other sessions and remember cookies find no user from then on. The panel
// fails to boot without a Profile.
func (p *Panel[U]) AccountDeletionFor[A ~func() auth.Ability[U]](ability A) *Panel[U] {
	if ability == nil {
		p.engine.checks.problem(errors.New("AccountDeletionFor needs an ability"))
	}

	return p.deletesAccounts(users.NamedOf(ability))
}

func (p *Panel[U]) deletesAccounts(ability *users.Named) *Panel[U] {
	p.engine.checks.sets("AccountDeletion")
	if p.engine.accountDeletion == nil {
		p.engine.accountDeletion = &accountDeletion{}
	}
	p.engine.accountDeletion.ability = ability
	p.engine.accountDeletion.delete = func(ctx context.Context, user auth.Authenticatable) error {
		return model.Delete(ctx, users.As[U](user))
	}

	return p
}

// OnAccountDeletion runs hook before the panel deletes a user who deletes
// their own account, inside the same transaction, to hand the user's
// records over or anonymize them. An error rolls the deletion back and
// keeps the account. The rows whose foreign keys cascade go with the user's
// row, as Halogen's own tables of access tokens, AI clients, conversations,
// saved views and notifications do, and those that null their key stay
// without an author, as a discussion's messages and the activity log's
// entries do.
func (p *Panel[U]) OnAccountDeletion(hook func(ctx context.Context, user *U) error) *Panel[U] {
	p.engine.checks.sets("OnAccountDeletion")
	if p.engine.accountDeletion == nil {
		p.engine.accountDeletion = &accountDeletion{}
	}
	p.engine.accountDeletion.hook = func(ctx context.Context, user auth.Authenticatable) error {
		return hook(ctx, users.As[U](user))
	}

	return p
}

func (p *panel) accountDeletionProblems() []error {
	switch {
	case p.accountDeletion == nil:
		return nil
	case p.accountDeletion.delete == nil:
		return []error{fmt.Errorf("halogen: the %s panel has OnAccountDeletion without AccountDeletion: add AccountDeletion or AccountDeletionFor", p.id)}
	case p.profile == nil:
		return []error{fmt.Errorf("halogen: the %s panel needs a Profile where users delete their account", p.id)}
	}

	return nil
}

func (p *panel) isDeletingAccounts() bool {
	return p.accountDeletion != nil && p.accountDeletion.delete != nil
}

// Why the user on r may not delete their account: they act as another, or the ability refuses them.
func (p *panel) accountDeletionDenial(r *web.Request) (*string, error) {
	if r.HasSession() && r.Session().Has(accountsession.ImpersonatorKey) {
		return new(p.trans(r, "auth.account_deletion.impersonating", nil)), nil
	}
	if p.accountDeletion.ability == nil {
		return nil, nil
	}
	err := p.accountDeletion.ability.Check(r)
	if denial, ok := errors.AsType[*auth.Denial](err); ok {
		return new(denial.Error()), nil
	}

	return nil, err
}

func (p *panel) profileAccountDeletion(r *web.Request, pg *schemaPage, props *pages.PagesShow) error {
	if !props.IsProfile || !p.isDeletingAccounts() {
		return nil
	}
	denial, err := p.accountDeletionDenial(r)
	props.AccountDeletion = schema.NewNullable(schema.AccountDeletionState{URL: p.ownURL(r, p.base(r)+"/"+pg.path()), Denial: denial})

	return err
}

func (p *panel) deleteAccount(r *web.Request) *web.Response {
	denial, err := p.accountDeletionDenial(r)
	if err != nil {
		return web.Fail(err)
	}
	if denial != nil {
		return web.Fail(web.Errorf(http.StatusForbidden, "%s", *denial))
	}
	if err := p.accounts.ConfirmBefore(r, deleteAccountQuery); err != nil {
		return web.Fail(err)
	}
	user := p.users.Current(r)
	deleted := accounts.AccountDeleted{Panel: p.path, Actor: user.AuthIdentifier(), IP: r.IP()}
	err = db.Transaction(r, func(ctx context.Context) error {
		if err := event.Dispatch(ctx, deleted); err != nil {
			return err
		}
		if p.accountDeletion.hook != nil {
			if err := p.accountDeletion.hook(ctx, user); err != nil {
				return err
			}
		}

		return inUse(ctx, p.accountDeletion.delete(ctx, user))
	})
	if err != nil {
		return web.Fail(err)
	}
	slog.WarnContext(r, "Panel account deleted", "panel", deleted.Panel, "actor", deleted.Actor, "ip", deleted.IP)
	// No other device's remember cookie finds the user any more, and Logout would write their row.
	if err := auth.LogoutCurrentDevice(r); err != nil {
		return web.Fail(err)
	}
	NewNotification(p.trans(r, "auth.account_deletion.deleted", nil)).Status(schema.StatusSuccess).send(r)
	inertia.ClearHistory(r)

	return p.redirectAcross(p.ownURL(r, p.loginPath()))
}
