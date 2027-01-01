package halogen

import (
	"context"
	"fmt"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/lang"
	"go.laravel.com/notification"

	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/markdown"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/schema"
)

// Notification is a message for the user: a toast on the page that the
// request leads to, such as after a save that redirects, or a notification
// that they keep in the panel's notifications until they remove it:
//
//	halogen.NewNotification("Saved").Status(schema.StatusSuccess).Send(r)
//
//	halogen.NewNotification("Export ready").
//		Icon(schema.IconDownload).
//		Actions(halogen.NewNotificationAction("Download").URL(export.URL)).
//		SendToDatabase(ctx, user)
//
// It is a notification.Notification[any] of Laravel's, whose message goes
// to the panel's notifications, so notification.Queue[any] stores it from
// the queue instead.
type Notification struct {
	toast schema.Notification
	// The labels of the title, the body and each action's label and tooltip, which read in the locale that the notification
	// is sent in.
	titleKey   *i18n.Label
	bodyKey    *i18n.Label
	actionKeys [][2]*i18n.Label
}

// NewNotification returns a notification titled title, an information unless
// Status sets otherwise, which reads in the locale that the notification is
// sent in.
func NewNotification[T i18n.Words](title T) *Notification {
	words, key := messages.WordsOf(title)

	return &Notification{toast: schema.Notification{Title: words, Status: schema.StatusInfo}, titleKey: key}
}

// Body sets the text under the title, as it is written, which reads in the
// locale of the request that sends the notification.
func (n *Notification) Body[T i18n.Words](body T) *Notification {
	words, key := messages.WordsOf(body)
	n.toast.Body, n.toast.BodyHTML, n.bodyKey = &words, nil, key

	return n
}

// MarkdownBody sets Markdown under the title, with GitHub's tables and
// strikethrough, such as "**Hello** moves to Friday.", in place of Body. It
// renders to HTML on the server, which keeps only the elements and the link
// schemes that a rich editor's content keeps, so a body built from what users
// wrote can't run script in the panel.
func (n *Notification) MarkdownBody(source string) *Notification {
	n.toast.BodyHTML, n.toast.Body, n.bodyKey = new(markdown.Document(source)), nil, nil

	return n
}

// Status sets how the notification reads: a success, a warning, a danger or
// an information, which gives its color and icon.
func (n *Notification) Status(status schema.Status) *Notification {
	n.toast.Status = status

	return n
}

// Color tints the notification's background, which has none unless set.
func (n *Notification) Color(color schema.Color) *Notification {
	n.toast.Color = color

	return n
}

// Icon sets the icon beside the title in place of the status's.
func (n *Notification) Icon(icon schema.Icon) *Notification {
	n.toast.Icon = icon

	return n
}

// IconColor sets the icon's color in place of the status's.
func (n *Notification) IconColor(color schema.Color) *Notification {
	n.toast.IconColor = color

	return n
}

// Duration sets how long the toast shows before it closes on its own.
func (n *Notification) Duration(duration time.Duration) *Notification {
	n.toast.Duration = new(schema.NewNotificationDuration(duration.Milliseconds()))

	return n
}

// Persistent keeps the toast on the page until the user closes it.
func (n *Notification) Persistent() *Notification {
	n.toast.Duration = &schema.NotificationDurationPersistent

	return n
}

// Actions adds the actions under the body, such as a link to the View page of
// the record that the notification names.
func (n *Notification) Actions(actions ...*NotificationAction) *Notification {
	for _, action := range actions {
		n.toast.Actions = append(n.toast.Actions, action.action)
		n.actionKeys = append(n.actionKeys, [2]*i18n.Label{action.labelKey, action.tooltipKey})
	}

	return n
}

// Toast returns the notification as the page of the request on ctx receives
// it, in that request's language, which an action's result, a scene of the
// docs or a test reads.
func (n *Notification) Toast(ctx context.Context) schema.Notification {
	return n.localized(ctx)
}

// Send shows the notification as a toast on the page that the request on
// ctx leads to, beside the toasts that the request sent before it, such as a
// hook's beside the save's own. The request's toasts are flashed together as
// toasts, in the order they were sent. Outside a panel's request, such as in
// a job, no page shows the toast, and Send does nothing. It fails, and shows
// nothing, when an action opens a URL whose scheme isn't http, https, mailto
// or tel.
func (n *Notification) Send(ctx context.Context) error {
	if err := checkNotification(n.toast); err != nil {
		return err
	}
	n.send(ctx)

	return nil
}

func (n *Notification) send(ctx context.Context) {
	collected, ok := ctx.Value(toastsKey{}).(*toasts)
	if !ok {
		return
	}
	collected.mu.Lock()
	defer collected.mu.Unlock()
	collected.list = append(collected.list, n.localized(ctx))
}

func (n *Notification) localized(ctx context.Context) schema.Notification {
	toast := n.toast
	if n.titleKey != nil {
		toast.Title = n.titleKey.Message(ctx)
	}
	if n.bodyKey != nil {
		toast.Body = new(n.bodyKey.Message(ctx))
	}
	toast.Actions = slices.Clone(toast.Actions)
	for i, keys := range n.actionKeys {
		if keys[0] != nil {
			toast.Actions[i].Label = keys[0].Message(ctx)
		}
		if keys[1] != nil {
			toast.Actions[i].Tooltip = new(keys[1].Message(ctx))
		}
	}

	return toast
}

// SendToDatabase stores the notification in user's notifications at once,
// through the channel of the store that a panel's DatabaseNotifications
// takes and shows, in the locale that the panel's PreferredLocaleFunc picks
// for user, or else the locale of ctx. QueueToDatabase stores it from the
// queue instead. It fails, and stores nothing, when an action opens a URL
// whose scheme isn't http, https, mailto or tel, or when the store fails.
// Laravel's notifications panic when no panel of the application takes a
// store.
func (n *Notification) SendToDatabase(ctx context.Context, user auth.Authenticatable) error {
	return notification.Send[any](ctx, &Notification{toast: n.localized(recipientContext(ctx, user))}, user)
}

// QueueToDatabase queues the notification for each of users, as
// notification.Queue does, worded in each one's locale as SendToDatabase
// picks it, and stores it from the queue once the current database
// transaction commits. It fails, and queues nothing, when an action opens a
// URL whose scheme isn't http, https, mailto or tel.
func (n *Notification) QueueToDatabase(ctx context.Context, users ...auth.Authenticatable) error {
	if err := checkNotification(n.toast); err != nil {
		return err
	}
	for _, user := range users {
		if err := notification.Queue[any](ctx, &Notification{toast: n.localized(recipientContext(ctx, user))}, user); err != nil {
			return err
		}
	}

	return nil
}

// recipientContext returns ctx in the locale that the panel of ctx picks for
// user with its PreferredLocaleFunc, or else in the one that the user prefers
// as a lang.Localized, if any.
func recipientContext(ctx context.Context, user auth.Authenticatable) context.Context {
	preferred := ""
	if localized, ok := user.(lang.Localized); ok {
		preferred = localized.PreferredLocale()
	}
	p, ok := ctx.Value(panelKey{}).(*panel)
	if !ok {
		return lang.WithLocale(ctx, preferred)
	}
	if p.languages.preferredLocaleFunc != nil {
		preferred = p.languages.preferredLocaleFunc(ctx, user)
	}
	if tag, ok := p.languages.translator.Negotiate(preferred); ok {
		return lang.WithLocale(ctx, tag)
	}

	return ctx
}

func readerLocale(ctx context.Context, user auth.Authenticatable) string {
	return i18n.Locale(recipientContext(ctx, user))
}

// Broadcast shows the notification as a toast in each page that user has
// open in a panel that broadcasts, and refreshes the count of their unread
// notifications there. It goes on the user's private channel,
// halogen-user.{key}, or halogen-user.{type}.{key} where the application's
// panels have users of several types, through the application's broadcast
// connection and its queue, so a page that is closed misses it, and SendToDatabase keeps it for
// them too. It reads in user's locale, as SendToDatabase picks it. It fails,
// and broadcasts nothing, when an action opens a URL whose scheme isn't http,
// https, mailto or tel, or when the queue fails.
func (n *Notification) Broadcast(ctx context.Context, user auth.Authenticatable) error {
	if err := checkNotification(n.toast); err != nil {
		return err
	}

	toast := n.localized(recipientContext(ctx, user))
	toast.IconNodes = icons.Of(toast)

	kind := reflect.TypeOf(user)
	if kind.Kind() == reflect.Pointer {
		kind = kind.Elem()
	}

	return broadcast.Send(ctx, userChannel(ctx, kind, user.AuthIdentifier()), notificationEvent, toast)
}

const notificationEvent = "halogen.notification"

// Two user types may share a key, so their channels carry the type.
func userChannel(ctx context.Context, kind reflect.Type, key string) broadcast.Channel {
	if name := registry.From(ctx).UserType(kind); name != "" {
		key = name + "." + key
	}

	return broadcast.Private("halogen-user." + key)
}

// Messages returns the notification's message for the panel's notifications,
// as Laravel's notifications build one for each user.
func (n *Notification) Messages(context.Context, any) (notification.Messages, error) {
	return notification.Messages{Channels: []any{databasenotifications.Message(n.toast)}}, nil
}

// A URL such as javascript:alert(1) would run script in the panel.
func checkNotification(toast schema.Notification) error {
	for _, action := range toast.Actions {
		if action.URL != nil && !safeurl.IsSafe(*action.URL) {
			return fmt.Errorf("halogen: the %s action of the notification %q opens %s: a notification's action opens a relative URL, or one whose scheme is http, https, mailto or tel", action.Name, toast.Title, *action.URL)
		}
		if action.RunURL != nil && !safeurl.IsWeb(*action.RunURL) {
			return fmt.Errorf("halogen: the %s action of the notification %q runs at %s: a notification's action runs at a relative URL, or one whose scheme is http or https, as the resource's RunURL gives", action.Name, toast.Title, *action.RunURL)
		}
	}

	return nil
}

// NotificationAction is an action under a notification: a link, the run of
// one of a resource's record actions on a record, or a button that marks
// the notification read or unread, or closes its toast.
type NotificationAction struct {
	action     schema.Action
	labelKey   *i18n.Label
	tooltipKey *i18n.Label
}

// NewNotificationAction returns an action labelled label, which reads in the
// locale of the notification's reader, named by the naming rule from its en
// words, which URL points somewhere or RunURL runs on the server.
func NewNotificationAction[T i18n.Words](label T) *NotificationAction {
	words, key := messages.WordsOf(label)

	return &NotificationAction{action: schema.Action{Name: names.Kebab(words), Label: words}, labelKey: key}
}

// Label sets the action's label in place of the one that named it, which keeps
// its name.
func (a *NotificationAction) Label[T i18n.Words](label T) *NotificationAction {
	a.action.Label, a.labelKey = messages.WordsOf(label)

	return a
}

// URL sets the page that the action opens.
func (a *NotificationAction) URL(url string) *NotificationAction {
	a.action.URL = &url

	return a
}

// RunURL sets the endpoint that the action posts to, which runs a record
// action on a record as the record's own trigger runs it, without a modal,
// under its Authorize and rate limit, with its toast and redirect as the
// answer: the URL that the resource's RunURL gives.
//
//	submit, err := posts.RunURL[admin.SubmitForReview](ctx, post)
//	halogen.NewNotification("A draft is finished").Actions(halogen.NewNotificationAction("Submit for review").RunURL(submit).Close())
func (a *NotificationAction) RunURL(url string) *NotificationAction {
	a.action.RunURL = &url

	return a
}

// OpenURLInNewTab opens the action's URL in a new tab.
func (a *NotificationAction) OpenURLInNewTab() *NotificationAction {
	a.action.OpenURLInNewTab = new(true)

	return a
}

// MarkAsRead marks the notification read as the user picks the action, as a
// link to what it names does.
func (a *NotificationAction) MarkAsRead() *NotificationAction {
	a.action.MarkAsRead = new(true)

	return a
}

// MarkAsUnread marks the notification unread as the user picks the action,
// for one that they mean to come back to.
func (a *NotificationAction) MarkAsUnread() *NotificationAction {
	a.action.MarkAsUnread = new(true)

	return a
}

// Close closes the toast as the user picks the action.
func (a *NotificationAction) Close() *NotificationAction {
	a.action.Close = new(true)

	return a
}

// Icon sets the action's icon.
func (a *NotificationAction) Icon(icon schema.Icon) *NotificationAction {
	a.action.Icon = icon

	return a
}

// Color sets the action's color.
func (a *NotificationAction) Color(color schema.Color) *NotificationAction {
	a.action.Color = color

	return a
}

// Button shows the action as a button.
func (a *NotificationAction) Button() *NotificationAction {
	a.action.View = schema.ActionViewButton

	return a
}

// Link shows the action as a link.
func (a *NotificationAction) Link() *NotificationAction {
	a.action.View = schema.ActionViewLink

	return a
}

// IconButton shows the action as its icon alone, with its label as the
// button's accessible name.
func (a *NotificationAction) IconButton() *NotificationAction {
	a.action.View = schema.ActionViewIconButton

	return a
}

// Tooltip sets the text that shows as the pointer rests on the action.
func (a *NotificationAction) Tooltip[T i18n.Words](tooltip T) *NotificationAction {
	words, key := messages.WordsOf(tooltip)
	a.action.Tooltip, a.tooltipKey = &words, key

	return a
}
