package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/config"
	"go.laravel.com/lang"
	"go.laravel.com/mail"
	"go.laravel.com/queue"

	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/discussions"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/discussion"
	"halogenhq.dev/halogen/internal/doctor"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// DiscussionStore is the table of the panel's discussions, which package
// discussions implements over the application's database: the messages of
// one context, a record of a resource or a page, and the users who write and
// read them. A key is a user's key as text. A store that is a
// laravel.Package, as that one is, registers with the panel that takes it. An
// application that implements its own registers discussions.NewChannel once,
// which delivers the messages' notifications.
//
// An application may implement one of its own. Halogen adds no method to it:
// what a later release asks of a store is an interface of its own, which a
// store may implement too.
type DiscussionStore[U auth.Authenticatable] interface {
	// Post writes message and returns its ID, a ULID.
	Post(ctx context.Context, message discussions.Message) (string, error)
	// Page returns up to limit of the context's messages, newest first,
	// older than the message before when it isn't empty.
	Page(ctx context.Context, context discussions.ContextRef, before string, limit int) ([]discussions.StoredMessage[U], error)
	// Find returns the context's message whose ID is id, deleted or not, or
	// nil.
	Find(ctx context.Context, context discussions.ContextRef, id string) (*discussions.StoredMessage[U], error)
	// Edit writes the message's new body and mentions, and when it was
	// edited.
	Edit(ctx context.Context, id, body string, mentions []jsontext.Value) error
	// Delete marks the message deleted, which keeps its row, so that its
	// replies keep their thread.
	Delete(ctx context.Context, id string) error
	// ForgetMessage deletes the message's row, that of an answer that never
	// came.
	ForgetMessage(ctx context.Context, id string) error
	// StartAnswer writes an answer of the assistant's that runs, without a
	// body, and returns its ID, a ULID.
	StartAnswer(ctx context.Context, answer discussions.Answer) (string, error)
	// CompleteAnswer writes the Markdown and what the model read of the
	// running answer whose ID is id, and reports false where it no longer
	// runs.
	CompleteAnswer(ctx context.Context, id, body string, read schema.DiscussionAnswerRead) (bool, error)
	// FailAnswer marks the running answer whose ID is id failed, and reports
	// false where it no longer runs.
	FailAnswer(ctx context.Context, id string) (bool, error)
	// IsAnswering reports whether an answer runs in the context.
	IsAnswering(ctx context.Context, context discussions.ContextRef) (bool, error)
	// Latest returns the ID of the context's newest message that isn't
	// deleted, or "". An answer counts once it completed.
	Latest(ctx context.Context, context discussions.ContextRef) (string, error)
	// Unread returns how many of the context's messages that reader didn't
	// write, and that aren't deleted, came after the message seen, or all of
	// them when seen is empty. An answer counts once it completed, for the
	// user who asked too.
	Unread(ctx context.Context, context discussions.ContextRef, reader *U, seen string) (int64, error)
	// Participants returns the authors of the thread of the message thread,
	// its own and its replies', whose accounts still exist.
	Participants(ctx context.Context, context discussions.ContextRef, thread string) ([]U, error)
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

type panelDiscussions struct {
	store discussionStore
	// The store as the host gave it, which may be a package of the application.
	given       any
	mutes       DiscussionMuteStore
	mailed      []DiscussionReason
	mailProblem error
}

// Discussions keeps the discussions of the resources and pages that ask for
// one, a resource's Discussions and a page's, in store, which every panel
// that has discussions takes the same:
//
//	panel.DatabaseNotifications(notifications).
//		Discussions(discussions.New[models.User]("halogen_discussion_messages"))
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
	p.engine.discussions.store, p.engine.discussions.given = nil, nil
	if store = storeOrNone(store); store != nil {
		p.engine.discussions.store, p.engine.discussions.given = discussionsOf[U]{store}, store
	}

	return p
}

// DiscussionMail mails the users whom a message notifies for one of reasons
// too, once the queue delivers the notification, with the same link. The
// email goes from its own job, SendDiscussionEmail, which checks again that
// the user may still read the discussion. The panel's user type is a
// mail.Recipient.
func (p *Panel[U]) DiscussionMail(reasons ...DiscussionReason) *Panel[U] {
	p.engine.discussions.mailed = append(p.engine.discussions.mailed, reasons...)
	if _, ok := any(new(U)).(mail.Recipient); !ok {
		p.engine.discussions.mailProblem = fmt.Errorf("DiscussionMail mails the discussions' notifications, but %s isn't a mail.Recipient: give it a MailAddress method", reflect.TypeFor[U]())
	}

	return p
}

func (d *panelDiscussions) isMailed(reason DiscussionReason) bool {
	return slices.Contains(d.mailed, reason)
}

func (p *panel) discussionProblems(booted map[*resource]bool) []error {
	var problems []error
	if p.discussions.store != nil && p.notifications.store == nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel's discussions notify through its database notifications: add DatabaseNotifications to the panel", p.id))
	}
	if len(p.discussions.mailed) > 0 && p.discussions.store == nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel's DiscussionMail mails the discussions' notifications: add Discussions to the panel", p.id))
	}
	if p.discussions.mutes != nil && p.discussions.store == nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel's DiscussionMutes keeps what users mute in its discussions: add Discussions to the panel", p.id))
	}
	if p.discussions.mailProblem != nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, p.discussions.mailProblem))
	}
	for _, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		asks := resource.exposure(p, bind.InterfaceAI).DiscussionFields != nil
		if !resource.hasDiscussions() {
			if asks {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource lets people ask the assistant in a discussion that no record has: add Discussions to the resource, or drop DiscussionFields", p.id, resource.Labels().Slug))
			}
			continue
		}
		switch {
		case p.discussions.store == nil:
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource has discussions, which the panel keeps nowhere: add Discussions to the panel", p.id, resource.Labels().Slug))
		case resource.isNested():
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource is nested, and a discussion is a top-level resource's: move Discussions to its parent", p.id, resource.Labels().Slug))
		case asks && p.ai.assistant == nil:
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource lets people ask the assistant in a discussion, an assistant that the panel lacks: add Assistant to the panel, or drop DiscussionFields", p.id, resource.Labels().Slug))
		}
	}
	for _, page := range p.pages {
		if page.discussions && p.discussions.store == nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s page has a discussion, which the panel keeps nowhere: add Discussions to the panel", p.id, page.path()))
		}
	}

	return problems
}

func (p *panel) discussionFindings(ctx context.Context) []doctor.Finding {
	var findings []doctor.Finding
	if store := p.discussions.store; store != nil {
		missing := tableFinding(ctx, store.HasTable, "discussion messages", "the discussions keep", "discussions")
		if len(missing) == 0 {
			missing = p.answerColumnFinding(ctx)
		}
		findings = append(findings, missing...)
	}
	if mutes := p.discussions.mutes; mutes != nil {
		findings = append(findings, tableFinding(ctx, mutes.HasTable, "muted discussions", "every discussion reads", "discussions")...)
	}
	if drafts := p.collaboration.drafts; drafts != nil {
		findings = append(findings, tableFinding(ctx, drafts.HasTable, "collaborative drafts", "the collaborative editors sync", "collaboration")...)
	}

	return findings
}

func (p *panel) answerColumnFinding(ctx context.Context) []doctor.Finding {
	store, ok := p.discussions.given.(interface {
		HasAnswerColumns(ctx context.Context) (bool, error)
	})
	if !ok {
		return nil
	}
	exists, err := store.HasAnswerColumns(ctx)
	if err != nil {
		return []doctor.Finding{failedFinding(ctx, "The table of discussion messages can't be read", err)}
	}
	if !exists {
		return []doctor.Finding{doctor.Blocker("The table of discussion messages has no columns for the assistant's answers: add `table.ULID(\"answers_id\").Nullable()`, `table.String(\"answer_status\").Length(16).Nullable()` and `table.JSON(\"answer_read\").Nullable()` in a migration.")}
	}

	return nil
}

func tableFinding(ctx context.Context, hasTable func(context.Context) (bool, error), rows, use, option string) []doctor.Finding {
	exists, err := hasTable(ctx)
	if err != nil {
		return []doctor.Finding{failedFinding(ctx, "The table of "+rows+" can't be read", err)}
	}
	if !exists {
		return []doctor.Finding{doctor.Blocker("The database has no table of " + rows + ", which " + use + ": run `halogen:install --" + option + "` and migrate.")}
	}

	return nil
}

const pruneChunk = 500

func (p *panel) pruneDiscussions(ctx context.Context) error {
	store := p.discussions.store
	if store == nil {
		return nil
	}
	for _, resource := range p.resources {
		if !resource.hasDiscussions() {
			continue
		}
		slug := resource.Labels().Slug
		keys, err := store.Keys(ctx, p.rowsPath(), slug)
		if err != nil {
			return err
		}
		for chunk := range slices.Chunk(keys, pruneChunk) {
			existing, err := resource.existingKeys(ctx, chunk)
			if err != nil {
				return err
			}
			gone := slices.DeleteFunc(slices.Clone(chunk), func(key string) bool { return slices.Contains(existing, key) })
			if len(gone) == 0 {
				continue
			}
			if _, err := store.Forget(ctx, p.rowsPath(), slug, gone); err != nil {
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

func init() {
	discussion.Deliver = deliverDiscussion
}

// The worker checks the user again, and drops a delivery to one who lost access since.
func deliverDiscussion(ctx context.Context, user string, d discussion.Delivery) error {
	p, err := registeredPanel(ctx, d.Panel)
	if err != nil {
		return err
	}

	return p.deliverDiscussion(ctx, user, d)
}

func (p *panel) deliverDiscussion(ctx context.Context, user string, d discussion.Delivery) error {
	_, recipient, toast, err := p.reached(ctx, user, d)
	if err != nil || recipient == nil {
		return err
	}
	if p.notifications.isOn() {
		if err := p.notifications.store.Store(ctx, user, databasenotifications.Message(toast)); err != nil {
			return err
		}
	}
	if !p.discussions.isMailed(DiscussionReason(d.Reason)) {
		return nil
	}
	_, err = queue.Dispatch(ctx, p.jobs.discussionEmail(user, d))

	return err
}

// The context is in the user's preferred language, or else the panel's, never the author's.
func (p *panel) reached(ctx context.Context, key string, d discussion.Delivery) (context.Context, auth.Authenticatable, schema.Notification, error) {
	if p.discussions.store == nil || p.notifications.store == nil {
		return nil, nil, schema.Notification{}, fmt.Errorf("halogen: the %s panel has no discussions to deliver: add Discussions and DatabaseNotifications to the panel", p.id)
	}
	users, err := p.discussions.store.users(ctx, []string{key})
	if err != nil || len(users) == 0 {
		return nil, nil, schema.Notification{}, err
	}
	recipient := users[0]
	_, req, err := restoreRequest(ctx, origin{Panel: p.id}, recipient)
	if err != nil {
		return nil, nil, schema.Notification{}, err
	}
	reading := recipientContext(lang.WithLocale(req, p.languages.panelLocale), recipient)
	reading, reached, err := p.enterDiscussion(reading, recipient, d.ContextType, d.ContextKey, optional.Value(d.Tenant))
	if err != nil || reached == nil {
		return nil, nil, schema.Notification{}, err
	}
	toast := d.Notification
	toast.Title = p.discussionTitle(reading, DiscussionReason(d.Reason), d.Author, reached.title)
	toast.Actions = slices.Clone(toast.Actions)
	for i := range toast.Actions {
		toast.Actions[i].Label = p.trans(reading, "discussions.notifications.open", nil)
		toast.Actions[i].URL = &reached.link
	}

	return reading, recipient, toast, nil
}

// SendDiscussionEmail is the job that mails a discussion's notification to
// one user, which the delivery of a panel with DiscussionMail dispatches
// once it stored the notification. It checks again, as it runs, that the
// user may still open the panel and read the discussion, and only then
// sends the DiscussionEmail, whose link leads to the page they reach the
// discussion through then.
type SendDiscussionEmail[U auth.Authenticatable] struct {
	// User is the user's key.
	User     string
	delivery discussion.Delivery
}

type queuedDiscussionEmail struct {
	User     string              `json:"user"`
	Delivery discussion.Delivery `json:"delivery"`
}

// MarshalJSON writes the job as the queue keeps it.
func (j SendDiscussionEmail[U]) MarshalJSON() ([]byte, error) {
	return json.Marshal(queuedDiscussionEmail{User: j.User, Delivery: j.delivery})
}

// UnmarshalJSON reads the job as the queue kept it.
func (j *SendDiscussionEmail[U]) UnmarshalJSON(data []byte) error {
	var queued queuedDiscussionEmail
	if err := json.Unmarshal(data, &queued); err != nil {
		return err
	}
	j.User, j.delivery = queued.User, queued.Delivery

	return nil
}

// JobName names the job by the panel's user type.
func (SendDiscussionEmail[U]) JobName() string {
	return jobName[U]("halogen.discussions.email")
}

// JobOptions tries the email three times, ten seconds and then a minute
// apart.
func (SendDiscussionEmail[U]) JobOptions() queue.Options {
	return queue.Options{Tries: 3, Backoff: []time.Duration{10 * time.Second, time.Minute}}
}

// Handle sends the email to a user who may still read the discussion.
func (j SendDiscussionEmail[U]) Handle(ctx context.Context) error {
	p, err := panelFor(ctx, j.delivery.Panel, reflect.TypeFor[U]())
	if err != nil {
		return err
	}
	if !p.discussions.isMailed(DiscussionReason(j.delivery.Reason)) {
		return nil
	}
	reading, recipient, toast, err := p.reached(ctx, j.User, j.delivery)
	if err != nil || recipient == nil {
		return err
	}
	muted, err := p.isMuted(reading, j.User, "")
	if err != nil || muted {
		return err
	}
	to, ok := recipient.(mail.Recipient)
	if !ok {
		return errors.New("halogen: the discussions' email goes to a mail.Recipient: give the panel's user type a MailAddress method")
	}

	email := discussionEmail(p.viewNamespace(), toast)
	if p.profile != nil && p.discussions.switchesMail() {
		if email.profile, err = panelURL(reading, p.profile.path(), "show"); err != nil {
			return err
		}
	}

	return mail.To(to).Locale(i18n.Locale(reading)).Send(reading, email)
}

// DiscussionEmail is a discussion's notification by email, which a panel
// with DiscussionMail sends from a SendDiscussionEmail: who mentioned the
// user or replied, and where, the start of the message, and the link to the
// page they reach the discussion on, in the user's language.
type DiscussionEmail struct {
	// Title is the notification's title, the email's subject.
	Title string
	// Excerpt is the start of the message.
	Excerpt string
	// Action is the link's label.
	Action string
	// URL is the page that the user reaches the discussion on.
	URL string
	// Where the user turns the emails off.
	profile string
	view    string
}

// Build returns the email.
func (e DiscussionEmail) Build(ctx context.Context) mail.Message {
	return mail.Message{Subject: e.Title, View: e.view, Data: struct {
		DiscussionEmail
		Reason, Profile, TurnOff, LinkHint string
	}{
		DiscussionEmail: e,
		Reason:          localize.Replace(messages.Message(ctx, "mail.discussion.reason"), map[string]string{"app": config.From(ctx).App.Name}),
		Profile:         e.profile,
		TurnOff:         messages.Message(ctx, "mail.discussion.turn_off"),
		LinkHint:        messages.Message(ctx, "mail.link"),
	}}
}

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
