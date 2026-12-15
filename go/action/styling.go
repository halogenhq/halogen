package action

import (
	"context"
	"fmt"
	"reflect"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// recordStyle is how a record action's trigger shows on each record, in
// place of its label, icon, color and badge.
type recordStyle[M any] struct {
	label func(record *M) string
	icon  func(record *M) schema.Icon
	color func(record *M) schema.Color
	badge func(record *M) *schema.NavigationBadge
}

func (s recordStyle[M]) isSet() bool {
	return s.label != nil || s.icon != nil || s.color != nil || s.badge != nil
}

// countBadge is the badge that an action on no record reads for the user
// on each request, over the user type that it takes.
type countBadge struct {
	user  reflect.Type
	badge func(ctx context.Context) (*schema.NavigationBadge, error)
}

// LabelFunc sets the trigger's label on each record to the one that label
// gives it, in place of the action's, as one action reads "Feature" or
// "Unfeature":
//
//	d.LabelFunc(func(post *models.Post) string {
//		if post.Featured {
//			return "Unfeature"
//		}
//		return "Feature"
//	})
//
// Only a record action has a record to read it from.
func (d *Definition[M, I]) LabelFunc(label func(record *M) string) *Definition[M, I] {
	d.style.label = label

	return d
}

// IconFunc sets the trigger's icon on each record to the one that icon
// gives it, in place of the action's. Only a record action has a record to
// read it from.
func (d *Definition[M, I]) IconFunc(icon func(record *M) schema.Icon) *Definition[M, I] {
	d.style.icon = icon

	return d
}

// ColorFunc sets the trigger's color on each record to the one that color
// gives it, in place of the action's. Only a record action has a record to
// read it from.
func (d *Definition[M, I]) ColorFunc(color func(record *M) schema.Color) *Definition[M, I] {
	d.style.color = color

	return d
}

// BadgeFunc sets the badge on the trigger's corner on each record to the
// one that badge gives it, or none for nil, in place of the action's
// CountBadge. Only a record action has a record to read it from.
func (d *Definition[M, I]) BadgeFunc(badge func(record *M) *schema.NavigationBadge) *Definition[M, I] {
	d.style.badge = badge

	return d
}

// CountBadgeFunc sets the badge on the trigger's corner to the one that
// badge reads for the request's user on each request, or none for nil, in
// place of the action's CountBadge, such as the count of the records that
// wait for them:
//
//	d.CountBadgeFunc(func(ctx context.Context, user *models.User) (*schema.NavigationBadge, error) {
//		pending, err := model.Query[models.Comment]().WhereEq("status", "pending").Count(ctx)
//		if err != nil || pending == 0 {
//			return nil, err
//		}
//		return &schema.NavigationBadge{Label: strconv.Itoa(pending), Color: halogen.ColorWarning}, nil
//	})
//
// Only an action on no record, a resource's or a page's, reads one: a
// record action reads its badge on each record with BadgeFunc. The panel
// fails to boot when U isn't the user of the action's resource or page.
func (d *Definition[M, I]) CountBadgeFunc[U any](badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *Definition[M, I] {
	d.countBadge = &countBadge{
		user:  reflect.TypeFor[U](),
		badge: func(ctx context.Context) (*schema.NavigationBadge, error) { return badge(ctx, auth.User[U](ctx)) },
	}

	return d
}

// AuthorizationMessage sets what AuthorizationTooltip and
// AuthorizationNotification show of a denial that gives no message of its
// own, such as auth.Allow(false), which otherwise hides the action.
func (d *Definition[M, I]) AuthorizationMessage[L i18n.Words](message L) *Definition[M, I] {
	d.deniedMessage, d.deniedMessageKey = i18n.WordsOf(message)

	return d
}

// SuccessNotificationTitle sets the title of a bulk run's toast when it ran
// on every selected record, in place of the panel's count of them.
func (d *Definition[M, I]) SuccessNotificationTitle[L i18n.Words](title L) *Definition[M, I] {
	d.successTitle, d.successTitleKey = i18n.WordsOf(title)

	return d
}

// FailureNotificationTitle sets the title of a bulk run's toast when it
// skipped or failed on some of the selected records, in place of the
// panel's count of them. The toast's body still counts them by reason.
func (d *Definition[M, I]) FailureNotificationTitle[L i18n.Words](title L) *Definition[M, I] {
	d.failureTitle, d.failureTitleKey = i18n.WordsOf(title)

	return d
}

// bindStyle sets what action shows of a denial without a message and of a
// bulk run, and binds its trigger's style on each record.
func (d *Definition[M, I]) bindStyle(action *bind.Action) {
	action.DeniedMessage, action.SuccessTitle, action.FailureTitle = d.deniedMessage, d.successTitle, d.failureTitle
	action.SetText("deniedMessage", bind.MessageOf(d.deniedMessageKey))
	action.SetText("successTitle", bind.MessageOf(d.successTitleKey))
	action.SetText("failureTitle", bind.MessageOf(d.failureTitleKey))
	if !d.style.isSet() {
		return
	}
	style := d.style
	action.Style = func(_ context.Context, record any) schema.RecordActionState {
		var state schema.RecordActionState
		typed := record.(*M)
		if style.label != nil {
			state.Label = new(style.label(typed))
		}
		if style.icon != nil {
			state.Icon = style.icon(typed)
		}
		if style.color != nil {
			state.Color = style.color(typed)
		}
		if style.badge != nil {
			state.Badge = style.badge(typed)
		}
		return state
	}
}

// recordStyleProblem says why an action on no record or on a selection
// can't have the trigger's style of each record, or "" when it has none.
func (d *Definition[M, I]) recordStyleProblem(name, kind string) error {
	if !d.style.isSet() {
		return nil
	}

	return fmt.Errorf("the %s action runs on %s, so it has no one record for LabelFunc, IconFunc, ColorFunc or BadgeFunc: give it a Label, an Icon, a Color or a CountBadge", name, kind)
}

// bindCountBadge binds the badge that action reads for each request's user,
// of the user type user, or refuses a record action's: it reads its badge
// on each record.
func (d *Definition[M, I]) bindCountBadge(action *bind.Action, user reflect.Type, recordLess bool) error {
	if d.countBadge == nil {
		return nil
	}
	if !recordLess {
		return fmt.Errorf("the %s action reads its badge for each request with CountBadgeFunc, which only an action on no record does: a record action reads one on each record with BadgeFunc", action.Schema.Name)
	}
	if user != nil && d.countBadge.user != user {
		return fmt.Errorf("the %s action's CountBadgeFunc takes a %s, but its user is a %s", action.Schema.Name, d.countBadge.user, user)
	}
	action.CountBadge = d.countBadge.badge

	return nil
}
