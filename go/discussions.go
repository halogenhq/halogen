package halogen

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"slices"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/mail"
	"go.laravel.com/notification"
	"go.laravel.com/queue"

	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/schema"
)

// DiscussionChannel is the name of the notification channel that delivers
// the discussions' notifications, which the application registers once,
// through the value of package discussions that it lists among its packages.
const DiscussionChannel = "halogen.discussion"

// DiscussionStore is the table of the panel's discussions, which package
// discussions implements over the application's database: the messages of
// one context, a record of a resource or a page, and the users who write and
// read them. A key is a user's key as text.
type DiscussionStore[U auth.Authenticatable] interface {
	// IsRegistered reports whether the application lists the store among
	// its packages, which delivers its notifications.
	IsRegistered() bool
	// Post writes message and returns its ID, a ULID.
	Post(ctx context.Context, message NewMessage) (string, error)
	// Page returns up to limit of the context's messages, newest first,
	// older than the message before when it isn't empty.
	Page(ctx context.Context, context ContextRef, before string, limit int) ([]StoredMessage[U], error)
	// Find returns the context's message whose ID is id, deleted or not, or
	// nil.
	Find(ctx context.Context, context ContextRef, id string) (*StoredMessage[U], error)
	// Edit writes the message's new body and mentions, and when it was
	// edited.
	Edit(ctx context.Context, id, body string, mentions []jsontext.Value) error
	// Delete marks the message deleted, which keeps its row, so that its
	// replies keep their thread.
	Delete(ctx context.Context, id string) error
	// Latest returns the ID of the context's newest message that isn't
	// deleted, or "".
	Latest(ctx context.Context, context ContextRef) (string, error)
	// Unread returns how many of the context's messages that reader didn't
	// write, and that aren't deleted, came after the message seen, or all of
	// them when seen is empty.
	Unread(ctx context.Context, context ContextRef, reader *U, seen string) (int64, error)
	// Participants returns the authors of the thread of the message thread,
	// its own and its replies', whose accounts still exist.
	Participants(ctx context.Context, context ContextRef, thread string) ([]U, error)
	// Users returns the users whose keys keys holds. A key that isn't one
	// of the users' is left out.
	Users(ctx context.Context, keys []string) ([]U, error)
	// SearchUsers returns up to limit users whose searched columns contain
	// search, whom the mention picker then narrows to those who may read the
	// context.
	SearchUsers(ctx context.Context, search string, limit int) ([]U, error)
	// Keys returns the keys of the contexts of the panel at panel of the
	// type contextType that have messages, each once.
	Keys(ctx context.Context, panel, contextType string) ([]string, error)
	// Forget deletes the messages of the contexts of the panel at panel of
	// the type contextType whose keys are keys, and returns how many it
	// deleted.
	Forget(ctx context.Context, panel, contextType string, keys []string) (int64, error)
	// HasTable reports whether the database has the store's table.
	HasTable(ctx context.Context) (bool, error)
}

// ContextRef is the context of a discussion as the table keys it: the
// panel's path, its type, a resource's slug or a page's, and its key, a
// record's primary key as text, or for a page the key of the tenant that it
// is discussed under, empty without one.
type ContextRef struct {
	Panel       string
	ContextType string
	Key         string
}

// NewMessage is a message to write.
type NewMessage struct {
	// Author is the author's key.
	Author string
	// Context is the discussion that it is posted in.
	Context ContextRef
	// Parent is the message that it replies to, which is never a reply
	// itself, or "".
	Parent string
	// Body is the message's Markdown.
	Body string
	// Mentions is the keys of the users whom it mentions and who may read
	// the context.
	Mentions []jsontext.Value
}

// StoredMessage is a message as the store reads it, with its author while
// their account exists.
type StoredMessage[U any] struct {
	ID        string
	Parent    string
	Author    *U
	Body      string
	Mentions  []jsontext.Value
	CreatedAt time.Time
	EditedAt  *time.Time
	DeletedAt *time.Time
}

// DiscussionReason is why a message notifies a user, which DiscussionMail
// mails for those it names.
type DiscussionReason string

// The reasons that a message notifies a user.
const (
	// DiscussionReasonMention is a message that mentions them.
	DiscussionReasonMention DiscussionReason = "mention"
	// DiscussionReasonReply is a reply in a thread that they took part in.
	DiscussionReasonReply DiscussionReason = "reply"
)

// panelDiscussions is the panel's discussions: their store, and which of
// their notifications go by email too.
type panelDiscussions[U auth.Authenticatable] struct {
	store  DiscussionStore[U]
	mailed []DiscussionReason
	// mailProblem is why the panel can't mail its discussions'
	// notifications, which DiscussionMail found.
	mailProblem error
}

// Discussions keeps the discussions of the resources and pages that ask for
// one, a resource's Discussions and a page's, in store, the value of
// package discussions that the application also lists among its packages:
//
//	panel.DatabaseNotifications(notifications).Discussions(admin.Discussions)
//
// A message notifies the users it mentions, and a reply its thread's
// participants, through the panel's DatabaseNotifications, which the panel
// needs. Reading a discussion takes what reading its record takes: the
// record within the user's scope and the policy's View, or its Update. The
// policy's Discuss decides who posts, the read access unless set, and its
// ModerateDiscussion who edits and deletes the others' messages, nobody
// unless set. A notification links each user to the page they reach the
// record through, and the queue checks again as it delivers it that they
// may still read it.
func (p *Panel[U]) Discussions(store DiscussionStore[U]) *Panel[U] {
	p.discussions.store = store

	return p
}

// DiscussionMail mails the users whom a message notifies for one of reasons
// too, once the queue delivers the notification, with the same link. The
// email goes from its own job, SendDiscussionEmail, which checks again that
// the user may still read the discussion. The panel's user type is a
// mail.Recipient.
func (p *Panel[U]) DiscussionMail(reasons ...DiscussionReason) *Panel[U] {
	p.discussions.mailed = append(p.discussions.mailed, reasons...)
	if _, ok := any(new(U)).(mail.Recipient); !ok {
		p.discussions.mailProblem = fmt.Errorf("DiscussionMail mails the discussions' notifications, but %s isn't a mail.Recipient: give it a MailAddress method", userTypeName[U]())
	}

	return p
}

// isMailed reports whether the panel mails the notifications of reason.
func (d *panelDiscussions[U]) isMailed(reason DiscussionReason) bool {
	return slices.Contains(d.mailed, reason)
}

// discussionProblems returns what keeps the panel's discussions from
// working: a store without database notifications, mail without a store, a
// resource with discussions in a panel without them, or a nested one.
func (p *Panel[U]) discussionProblems(booted map[AnyResource]bool) []error {
	var problems []error
	if p.discussions.store != nil && p.notifications.store == nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel's discussions notify through its database notifications: add DatabaseNotifications to the panel", p.id))
	}
	if len(p.discussions.mailed) > 0 && p.discussions.store == nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel's DiscussionMail mails the discussions' notifications: add Discussions to the panel", p.id))
	}
	if p.discussions.mailProblem != nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, p.discussions.mailProblem))
	}
	for _, resource := range p.resources {
		if !booted[resource] || !hasDiscussions(resource) {
			continue
		}
		switch {
		case p.discussions.store == nil:
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource has discussions, which the panel keeps nowhere: add Discussions to the panel", p.id, resource.Labels().Slug))
		case parentOf(resource) != nil:
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource is nested, and a discussion is a top-level resource's: move Discussions to its parent", p.id, resource.Labels().Slug))
		}
	}
	for _, page := range p.pages {
		if discussed, ok := page.(interface{ hasDiscussions() bool }); ok && discussed.hasDiscussions() && p.discussions.store == nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s page has a discussion, which the panel keeps nowhere: add Discussions to the panel", p.id, page.pageSlug()))
		}
	}

	return problems
}

// registerDiscussions refuses a store that the application doesn't list,
// whose channel would deliver nothing, and registers the job that mails the
// discussions' notifications.
func (p *Panel[U]) registerDiscussions(app *laravel.Registrar) error {
	if p.discussions.store == nil {
		return nil
	}
	if !p.discussions.store.IsRegistered() {
		return fmt.Errorf("halogen: the %s panel keeps discussions that the application doesn't register: list their discussions value among its packages before the panel, as Packages: []laravel.Package{discussions, panel}", p.id)
	}
	app.Jobs(SendDiscussionEmail[U]{})

	return nil
}

// discussionFindings returns what halogen:doctor finds of the panel's
// discussions and drafts: a table that the database lacks.
func (p *Panel[U]) discussionFindings(ctx context.Context) []string {
	var findings []string
	if store := p.discussions.store; store != nil {
		findings = append(findings, tableFinding(ctx, store.HasTable, "discussion messages", "the discussions keep")...)
	}
	if drafts := p.collaboration.drafts; drafts != nil {
		findings = append(findings, tableFinding(ctx, drafts.HasTable, "collaborative drafts", "the collaborative editors sync")...)
	}

	return findings
}

// tableFinding returns the doctor's finding of the table of rows, which
// use says what keeps, when hasTable doesn't find it.
func tableFinding(ctx context.Context, hasTable func(context.Context) (bool, error), rows, use string) []string {
	exists, err := hasTable(ctx)
	if err != nil {
		return []string{"The table of " + rows + " can't be read: " + err.Error()}
	}
	if !exists {
		return []string{"The database has no table of " + rows + ", which " + use + ": run its migration."}
	}

	return nil
}

// pruneChunk is how many records' keys one query of the prune checks.
const pruneChunk = 500

// pruneDiscussions deletes the messages of the records that no longer
// exist, which each resource with discussions finds among the contexts that
// have messages.
func (p *Panel[U]) pruneDiscussions(ctx context.Context) error {
	store := p.discussions.store
	if store == nil {
		return nil
	}
	for _, resource := range p.resources {
		discussed, ok := resource.(ResourceDiscussions)
		if !ok || !discussed.HasDiscussions() {
			continue
		}
		slug := resource.Labels().Slug
		keys, err := store.Keys(ctx, p.path, slug)
		if err != nil {
			return err
		}
		for chunk := range slices.Chunk(keys, pruneChunk) {
			existing, err := discussed.ExistingKeys(ctx, chunk)
			if err != nil {
				return err
			}
			gone := slices.DeleteFunc(slices.Clone(chunk), func(key string) bool { return slices.Contains(existing, key) })
			if len(gone) == 0 {
				continue
			}
			if _, err := store.Forget(ctx, p.path, slug, gone); err != nil {
				return err
			}
		}
	}

	return nil
}

// DiscussionChanged is the broadcast of a message of a discussion that was
// posted, edited or deleted, on the context's private channel. It carries
// the message's ID alone, since everyone on the channel receives it, and
// each page that shows the discussion reloads it under its user's access.
type DiscussionChanged struct {
	// Message is the message's ID.
	Message string `json:"message"`
	channel string
}

// BroadcastOn returns the context's channel.
func (e DiscussionChanged) BroadcastOn() []broadcast.Channel {
	return []broadcast.Channel{broadcast.Private(e.channel)}
}

// DiscussionDelivery is a discussion's notification to one user, which the
// queue keeps until it is delivered: the panel that delivers it, by its ID,
// the discussion as the table keys it, the segment of the tenant that the
// message was posted under, why the message notifies the user, and the
// notification, whose action the delivery points at the page that the user
// reaches the discussion through.
type DiscussionDelivery struct {
	Panel        string              `json:"panel"`
	ContextType  string              `json:"context_type"`
	ContextKey   string              `json:"context_key"`
	Tenant       *string             `json:"tenant"`
	Reason       DiscussionReason    `json:"reason"`
	Notification schema.Notification `json:"notification"`
}

// Validate fails when one of the notification's actions opens a URL that a
// notification may not open, such as javascript:alert(1).
func (d DiscussionDelivery) Validate() error {
	for _, action := range d.Notification.Actions {
		if action.URL != nil && !safeurl.IsSafe(*action.URL) {
			return fmt.Errorf("halogen: the %s action of the discussion's notification %q opens %s: a notification's action opens a relative URL, or one whose scheme is http, https, mailto or tel", action.Name, d.Notification.Title, *action.URL)
		}
	}

	return nil
}

// DiscussionNotification is the notification of a message to each user it
// notifies, which the panel queues and the DiscussionChannel delivers.
type DiscussionNotification struct {
	Delivery DiscussionDelivery
}

// Messages returns the delivery, the discussions' channel's message.
func (n DiscussionNotification) Messages(any) (notification.Messages, error) {
	return notification.Messages{Channels: []any{n.Delivery}}, nil
}

// NewDiscussionChannel returns the notification channel of the
// discussions of the panels whose users are U, which package discussions
// registers: it delivers each queued notification through its panel, which
// checks again that the user may open the panel, belongs to the tenant and
// may read the discussion, and drops a notification to one who has lost
// access since.
func NewDiscussionChannel[U auth.Authenticatable]() notification.Channel {
	return notification.NewChannel(DiscussionChannel, func(user auth.Authenticatable) string { return user.AuthIdentifier() }, DeliverDiscussion[U])
}

// DeliverDiscussion delivers d to the user whose key is user, as the queue's
// worker does: once the user still exists, may open the panel, belongs to
// the delivery's tenant and may read the discussion, it stores the
// notification in their database notifications, its action leading to the
// page they reach the discussion through, and in a panel that mails the
// notification's reason, dispatches its SendDiscussionEmail. A delivery to a
// user who has lost access since is dropped.
func DeliverDiscussion[U auth.Authenticatable](ctx context.Context, user string, d DiscussionDelivery) error {
	p, err := panelFor[U](ctx, d.Panel)
	if err != nil {
		return err
	}
	recipient, toast, err := p.reached(ctx, user, d)
	if err != nil || recipient == nil {
		return err
	}
	if err := p.notifications.store.Store(ctx, user, databasenotifications.Message(toast)); err != nil {
		return err
	}
	if !p.discussions.isMailed(d.Reason) {
		return nil
	}
	_, err = queue.Dispatch(ctx, SendDiscussionEmail[U]{User: user, Delivery: d})

	return err
}

// reached returns the user whose key is key, and d's notification as they
// receive it now, with its actions leading to the page they reach the
// discussion through, when they still exist, may open the panel, belong to
// the delivery's tenant and may read the discussion; no user otherwise.
func (p *Panel[U]) reached(ctx context.Context, key string, d DiscussionDelivery) (*U, schema.Notification, error) {
	if p.discussions.store == nil || p.notifications.store == nil {
		return nil, schema.Notification{}, fmt.Errorf("halogen: the %s panel has no discussions to deliver: add Discussions and DatabaseNotifications to the panel", p.id)
	}
	users, err := p.discussions.store.Users(ctx, []string{key})
	if err != nil || len(users) == 0 {
		return nil, schema.Notification{}, err
	}
	recipient := &users[0]
	at := origin{Panel: p.id}
	if d.Tenant != nil {
		at.Tenant = *d.Tenant
	}
	_, req, err := restoreRequest(ctx, at, recipient)
	if err != nil {
		return nil, schema.Notification{}, err
	}
	reached, err := p.reach(req, recipient, d.ContextType, d.ContextKey, at.Tenant)
	if err != nil || reached == nil {
		return nil, schema.Notification{}, err
	}
	toast := d.Notification
	toast.Actions = slices.Clone(toast.Actions)
	for i := range toast.Actions {
		toast.Actions[i].URL = &reached.link
	}

	return recipient, toast, nil
}

// SendDiscussionEmail is the job that mails a discussion's notification to
// one user, which the delivery of a panel with DiscussionMail dispatches
// once it stored the notification. It checks again, as it runs, that the
// user may still open the panel and read the discussion, and only then
// sends the DiscussionEmail, whose link leads to the page they reach the
// discussion through then.
type SendDiscussionEmail[U auth.Authenticatable] struct {
	// User is the user's key.
	User string `json:"user"`
	// Delivery is the notification that the email repeats.
	Delivery DiscussionDelivery `json:"delivery"`
}

// JobName names the job by the panel's user type.
func (SendDiscussionEmail[U]) JobName() string {
	return "halogen.discussions.email:" + userTypeName[U]()
}

// JobOptions tries the email three times, ten seconds and then a minute
// apart.
func (SendDiscussionEmail[U]) JobOptions() queue.Options {
	return queue.Options{Tries: 3, Backoff: []time.Duration{10 * time.Second, time.Minute}}
}

// Handle sends the email to a user who may still read the discussion.
func (j SendDiscussionEmail[U]) Handle(ctx context.Context) error {
	p, err := panelFor[U](ctx, j.Delivery.Panel)
	if err != nil {
		return err
	}
	if !p.discussions.isMailed(j.Delivery.Reason) {
		return nil
	}
	recipient, toast, err := p.reached(ctx, j.User, j.Delivery)
	if err != nil || recipient == nil {
		return err
	}
	to, ok := any(recipient).(mail.Recipient)
	if !ok {
		return errors.New("halogen: the discussions' email goes to a mail.Recipient: give the panel's user type a MailAddress method")
	}

	return mail.To(to).Send(ctx, discussionEmail(p.viewNamespace(), toast))
}

// DiscussionEmail is a discussion's notification by email, which a panel
// with DiscussionMail sends from a SendDiscussionEmail: who mentioned the
// user or replied, and where, the start of the message, and the link to the
// page they reach the discussion on.
type DiscussionEmail struct {
	// Title is the notification's title, the email's subject.
	Title string
	// Excerpt is the start of the message.
	Excerpt string
	// Action is the link's label.
	Action string
	// URL is the page that the user reaches the discussion on.
	URL  string
	view string
}

// Build returns the email.
func (e DiscussionEmail) Build() mail.Message {
	return mail.Message{Subject: e.Title, View: e.view, Data: e}
}

// discussionEmail returns the email of toast, whose first action leads to
// the discussion, in the views of the panel whose namespace is namespace.
func discussionEmail(namespace string, toast schema.Notification) DiscussionEmail {
	email := DiscussionEmail{Title: toast.Title, view: namespace + "::mail.discussion"}
	if toast.Body != nil {
		email.Excerpt = *toast.Body
	}
	if len(toast.Actions) > 0 {
		email.Action = toast.Actions[0].Label
		if toast.Actions[0].URL != nil {
			email.URL = *toast.Actions[0].URL
		}
	}

	return email
}
