package action

import (
	"context"
	"fmt"
	"reflect"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

type recordStyle[M any] struct {
	label   func(ctx context.Context, record *M) string
	icon    func(record *M) schema.Icon
	color   func(record *M) schema.Color
	tooltip func(ctx context.Context, record *M) string
	badge   func(ctx context.Context, record *M) *schema.NavigationBadge
}

func (s recordStyle[M]) isSet() bool {
	return s.label != nil || s.icon != nil || s.color != nil || s.tooltip != nil || s.badge != nil
}

type countBadge struct {
	user  reflect.Type
	badge func(ctx context.Context) (*schema.NavigationBadge, error)
}

// LabelFunc sets the trigger's label on each record to the one that label
// gives it, in place of the action's, as one action reads "Feature" or
// "Unfeature":
//
//	d.LabelFunc(func(_ context.Context, post *models.Post) string {
//		if post.Featured {
//			return "Unfeature"
//		}
//		return "Feature"
//	})
//
// Only a record action has a record to read it from.
func (d *Definition[M, I]) LabelFunc[L i18n.Words](label func(ctx context.Context, record *M) L) *Definition[M, I] {
	d.style.label = func(ctx context.Context, record *M) string { return i18n.LabelOf(label(ctx, record)).Message(ctx) }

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

// TooltipFunc sets the trigger's tooltip on each record to the one that
// tooltip gives it, in place of the action's, which shows for an empty one,
// such as why a record disables the action:
//
//	d.DisabledFunc(func(post *models.Post) bool { return post.Archived }).
//		TooltipFunc(func(_ context.Context, post *models.Post) string {
//			if !post.Archived {
//				return ""
//			}
//			return "An archived post stays as it is."
//		})
//
// The message of a denial that AuthorizationTooltip shows comes first. Only
// a record action has a record to read it from.
func (d *Definition[M, I]) TooltipFunc[L i18n.Words](tooltip func(ctx context.Context, record *M) L) *Definition[M, I] {
	d.style.tooltip = func(ctx context.Context, record *M) string { return i18n.LabelOf(tooltip(ctx, record)).Message(ctx) }

	return d
}

// BadgeFunc sets the badge on the trigger's corner on each record to the
// one that badge gives it, or none for nil, in place of the action's
// CountBadge. Only a record action has a record to read it from.
func (d *Definition[M, I]) BadgeFunc(badge func(ctx context.Context, record *M) *schema.NavigationBadge) *Definition[M, I] {
	d.style.badge = badge

	return d
}

// CountBadgeFunc sets the badge on the trigger's corner to the one that
// badge reads for the page's user, or none for nil, in place of the
// action's CountBadge, such as the count of the records that wait for them.
// The page reads it after it shows, so a slow count doesn't hold it up:
//
//	d.CountBadgeFunc(func(ctx context.Context, user *models.User) (*schema.NavigationBadge, error) {
//		pending, err := model.Query[models.Comment]().WhereEq("status", "pending").Count(ctx)
//		if err != nil || pending == 0 {
//			return nil, err
//		}
//		return &schema.NavigationBadge{Label: strconv.Itoa(pending), Color: schema.ColorWarning}, nil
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

// PastLabel sets what the activity log says of a run, as "Approved" for an
// action labelled "Approve". Without it, the log says "Ran Approve", or what
// the panel's translations give activity.event.approve.
func (d *Definition[M, I]) PastLabel[L i18n.Words](label L) *Definition[M, I] {
	d.past, d.pastKey = messages.WordsOf(label)

	return d
}

// AuthorizationMessage sets what AuthorizationTooltip and
// AuthorizationNotification show of a denial that gives no message of its
// own, such as auth.Allow(false), which otherwise hides the action.
func (d *Definition[M, I]) AuthorizationMessage[L i18n.Words](message L) *Definition[M, I] {
	d.deniedMessage, d.deniedMessageKey = messages.WordsOf(message)

	return d
}

// SuccessNotificationTitle sets the title of a bulk run's toast when it ran
// on every selected record, in place of the panel's count of them.
func (d *Definition[M, I]) SuccessNotificationTitle[L i18n.Words](title L) *Definition[M, I] {
	d.successTitle, d.successTitleKey = messages.WordsOf(title)

	return d
}

// FailureNotificationTitle sets the title of a bulk run's toast when it
// skipped or failed on some of the selected records, in place of the
// panel's count of them. The toast's body still counts them by reason.
func (d *Definition[M, I]) FailureNotificationTitle[L i18n.Words](title L) *Definition[M, I] {
	d.failureTitle, d.failureTitleKey = messages.WordsOf(title)

	return d
}

func (d *Definition[M, I]) bindStyle(action *bind.Action) {
	action.DeniedMessage, action.SuccessTitle, action.FailureTitle = d.deniedMessage, d.successTitle, d.failureTitle
	action.Schema.PastLabel = optional.Of(d.past)
	action.SetText("pastLabel", bind.MessageOf(d.pastKey))
	action.SetText("deniedMessage", bind.MessageOf(d.deniedMessageKey))
	action.SetText("successTitle", bind.MessageOf(d.successTitleKey))
	action.SetText("failureTitle", bind.MessageOf(d.failureTitleKey))
	if !d.style.isSet() {
		return
	}
	style := d.style
	action.Style = func(ctx context.Context, record any) schema.RecordActionState {
		var state schema.RecordActionState
		typed := rows.As[M](record)
		if style.label != nil {
			state.Label = new(style.label(ctx, typed))
		}
		if style.icon != nil {
			state.Icon = style.icon(typed)
		}
		if style.color != nil {
			state.Color = style.color(typed)
		}
		if style.tooltip != nil {
			if tooltip := style.tooltip(ctx, typed); tooltip != "" {
				state.Tooltip = &tooltip
			}
		}
		if style.badge != nil {
			state.Badge = style.badge(ctx, typed)
		}
		return state
	}
}

func (d *Definition[M, I]) recordStyleProblem(name, kind string) error {
	if !d.style.isSet() {
		return nil
	}

	return fmt.Errorf("the %s action runs on %s, so it has no one record for LabelFunc, IconFunc, ColorFunc, TooltipFunc or BadgeFunc: give it a Label, an Icon, a Color, a Tooltip or a CountBadge", name, kind)
}

// A record action reads its badge on each record, with BadgeFunc.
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
	action.Schema.CountBadge = new(true)

	return nil
}
