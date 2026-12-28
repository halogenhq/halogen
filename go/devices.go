package halogen

import (
	"net/http"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/useragent"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

const devicesShown = 50

// OtherDevicesLoggedOut is a user who logged out every device but the one
// they are on, from their profile.
type OtherDevicesLoggedOut struct {
	Panel string
	Actor string
	IP    string
}

// WithoutDevices leaves the devices that a user is logged in on out of the
// Profile, such as for an account that several people share: each would see
// the others' addresses, and could log them out.
//
// The list reads Laravel's sessions table, so it needs the database session
// driver. With another, or where the application has users of several types,
// whose IDs the table can't tell apart, the section has its button alone.
// Only the host sets it.
func (p *Panel[U]) WithoutDevices() *Panel[U] {
	p.engine.checks.hostOnly("WithoutDevices")
	p.engine.withoutDevices = true

	return p
}

func (p *panel) profileDevices(r *web.Request, props *pages.PagesShow) error {
	if !props.IsProfile || p.withoutDevices || isImpersonating(r) {
		return nil
	}
	var state schema.DevicesState
	if p.accounts.HasPassword(p.users.Current(r)) {
		state.LogoutURL = p.ownURL(r, p.base(r)+"/devices")
	}
	if p.canListDevices(r) {
		var err error
		if state.Items, state.More, err = devices(r); err != nil {
			return err
		}
	}
	if state.LogoutURL != "" || state.Items != nil {
		props.Devices = schema.NewNullable(state)
	}

	return nil
}

// A row holds the ID of its user without their type, so another type's user with the same ID would pass for this one.
func (p *panel) canListDevices(r *web.Request) bool {
	return config.From(r).Session.Driver == "database" && registry.From(r).UserType(p.users.Type()) == "" && p.users.IsOnlyTypeOf(p.web.Web)
}

func devices(r *web.Request) ([]schema.Device, int64, error) {
	settings := config.From(r).Session
	ctx := db.Writer(r)
	if settings.Connection != "" {
		ctx = db.Writer(db.Connection(r, settings.Connection))
	}
	type sessionRow struct {
		IPAddress    *string `db:"ip_address"`
		UserAgent    *string `db:"user_agent"`
		LastActivity time.Time
	}
	others := db.Table(settings.Table).
		WhereEq("user_id", auth.ID(r)).
		Where("id", "<>", r.Session().ID()).
		Where("last_activity", ">", date.Now(r).Add(-settings.Lifetime))
	rows, err := others.Select("ip_address", "user_agent", "last_activity").
		OrderByDesc("last_activity").Limit(devicesShown - 1).Get[sessionRow](ctx)
	if err != nil {
		return nil, 0, err
	}
	items := []schema.Device{device(r.UserAgent(), r.IP(), date.Now(r), true)}
	for _, row := range rows {
		items = append(items, device(optional.Value(row.UserAgent), optional.Value(row.IPAddress), row.LastActivity, false))
	}
	if len(rows) < devicesShown-1 {
		return items, 0, nil
	}
	count, err := others.Count(ctx)

	return items, int64(max(0, count-len(rows))), err
}

func device(agent, ip string, activeAt time.Time, isCurrent bool) schema.Device {
	read := useragent.Read(agent)

	return schema.Device{
		Browser: read.Browser, System: read.System, Kind: read.Kind,
		IPAddress: ip, IsCurrent: isCurrent, LastActiveAt: activeAt.UTC().Format(time.RFC3339),
	}
}

func isImpersonating(r *web.Request) bool {
	return r.HasSession() && r.Session().Has(accountsession.ImpersonatorKey)
}

func (p *panel) logOutOtherDevices(r *web.Request) *web.Response {
	if isImpersonating(r) {
		return web.Fail(web.Errorf(http.StatusForbidden, "%s", p.trans(r, "auth.devices.impersonating", nil)))
	}
	if !p.accounts.HasPassword(p.users.Current(r)) {
		return web.Abort(http.StatusNotFound)
	}
	if err := p.countPassword(r); err != nil {
		return web.Fail(err)
	}
	var form struct {
		Password string `json:"password"`
	}
	if err := r.ValidateInto(&form, validate.Worded(rule.Field(&form.Password, rule.Required))...); err != nil {
		return web.Fail(err)
	}
	if !auth.CheckPassword(r, form.Password) {
		return web.Invalid("password", messages.Message(r, "validation.current_password"))
	}
	if err := auth.LogoutOtherDevices(r, form.Password); err != nil {
		return web.Fail(err)
	}
	p.keepOtherUserTypes(r)
	dispatch(r, OtherDevicesLoggedOut{Panel: p.path, Actor: auth.ID(r), IP: r.IP()})
	NewNotification(p.trans(r, "auth.devices.logged_out", nil)).Status(schema.StatusSuccess).send(r)

	return web.Back()
}
