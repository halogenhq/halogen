// Package discussion holds what a panel's discussions queue outside the
// panel: the notification of a message to one user, the channel of
// Laravel's notifications that delivers it, and the rules of a message's
// mentions, excerpt and timestamps.
package discussion

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"slices"
	"strconv"
	"strings"
	"time"
	"unicode"

	"go.laravel.com/auth"
	"go.laravel.com/notification"

	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/schema"
)

// Channel is the name of the notification channel that delivers the
// discussions' notifications, which package discussions registers once.
const Channel = "halogen.discussion"

const (
	// excerpt is how much of a message a notification quotes.
	excerpt = 140
	// MaxMentions is how many users one message may mention.
	MaxMentions = 20
)

// Delivery is a discussion's notification to one user, which the queue
// keeps until it is delivered: the panel that delivers it, by its ID, the
// discussion as the table keys it, the key, as text, of the tenant that the
// message was posted under, why the message notifies the user, and the
// notification, whose action the delivery points at the page that the user
// reaches the discussion through.
type Delivery struct {
	Panel        string              `json:"panel"`
	ContextType  string              `json:"context_type"`
	ContextKey   string              `json:"context_key"`
	Tenant       *string             `json:"tenant"`
	Reason       string              `json:"reason"`
	Notification schema.Notification `json:"notification"`
}

// Validate fails when one of the notification's actions opens a URL that a
// notification may not open, such as javascript:alert(1).
func (d Delivery) Validate() error {
	for _, action := range d.Notification.Actions {
		if action.URL != nil && !safeurl.IsSafe(*action.URL) {
			return fmt.Errorf("halogen: the %s action of the discussion's notification %q opens %s: a notification's action opens a relative URL, or one whose scheme is http, https, mailto or tel", action.Name, d.Notification.Title, *action.URL)
		}
	}

	return nil
}

// Notification is the notification of a message to each user it notifies,
// which the panel queues and the Channel delivers.
type Notification struct {
	Delivery Delivery
}

// Messages returns the delivery, the discussions' channel's message.
func (n Notification) Messages(any) (notification.Messages, error) {
	return notification.Messages{Channels: []any{n.Delivery}}, nil
}

// Deliver delivers d to the user whose key is user, as the queue's worker
// does, through the panel that d names, which checks again that the user may
// open the panel, belongs to the tenant and may read the discussion. The
// root package sets it as it loads.
var Deliver func(ctx context.Context, user string, d Delivery) error

// NewChannel returns the notification channel of the discussions, which
// delivers each queued notification with Deliver.
func NewChannel() notification.Channel {
	return notification.NewChannel(Channel, func(user auth.Authenticatable) string { return user.AuthIdentifier() }, func(ctx context.Context, user string, d Delivery) error {
		return Deliver(ctx, user, d)
	})
}

// Excerpt returns the start of body, on one line, cut at 140 characters.
func Excerpt(body string) string {
	line := []rune(strings.Join(strings.Fields(body), " "))
	if len(line) <= excerpt {
		return string(line)
	}

	return strings.TrimRightFunc(string(line[:excerpt]), unicode.IsSpace) + "…"
}

// Mentions returns the keys of the users that a composer's mentions hold,
// as JSON.
func Mentions(mentioned []any) []jsontext.Value {
	keys := make([]jsontext.Value, 0, len(mentioned))
	for _, key := range mentioned {
		if encoded, err := json.Marshal(key); err == nil {
			keys = append(keys, encoded)
		}
	}

	return keys
}

// DistinctMentions returns keys without author's and without repeats, at
// most MaxMentions of them, compared as text, so that 7 and "7" are the
// same user.
func DistinctMentions(keys []jsontext.Value, author string) []jsontext.Value {
	seen := []string{author}
	distinct := []jsontext.Value{}
	for _, key := range keys {
		text := MentionText(key)
		if !slices.Contains(seen, text) && len(distinct) < MaxMentions {
			seen = append(seen, text)
			distinct = append(distinct, key)
		}
	}

	return distinct
}

// UnnotifiedMentions returns the keys among mentioned that notified doesn't
// hold, author's aside: the mentions that notified nobody, as the request
// sent them.
func UnnotifiedMentions(mentioned, notified []jsontext.Value, author string) []jsontext.Value {
	return slices.DeleteFunc(DistinctMentions(mentioned, author), func(key jsontext.Value) bool {
		return slices.ContainsFunc(notified, func(reached jsontext.Value) bool { return MentionText(reached) == MentionText(key) })
	})
}

// MentionText returns a mentioned key as text: a string's value, or its
// JSON otherwise.
func MentionText(key jsontext.Value) string {
	var text string
	if json.Unmarshal(key, &text) == nil {
		return text
	}
	compact := key.Clone()
	if compact.Compact() != nil {
		return string(key)
	}

	return string(compact)
}

// MentionKey returns a mentioned key as the contract writes a user's key:
// an integer, or a string, as which any other JSON reads.
func MentionKey(key jsontext.Value) schema.RecordKey {
	var number int64
	if key.Kind() == '0' && json.Unmarshal(key, &number) == nil {
		return schema.IntKey(number)
	}

	return schema.StringKey(MentionText(key))
}

// UserKey returns the key of the user whose auth identifier is identifier,
// as a message stores it: a number when it is an integer.
func UserKey(identifier string) jsontext.Value {
	if _, err := strconv.ParseInt(identifier, 10, 64); err == nil {
		return jsontext.Value(identifier)
	}
	encoded, _ := json.Marshal(identifier)

	return encoded
}

// Timestamp returns at in RFC 3339, in UTC.
func Timestamp(at time.Time) string {
	return at.UTC().Format(time.RFC3339Nano)
}
