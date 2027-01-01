package halogen

import (
	"context"
	"net/http"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// DiscussionMuteStore keeps what users muted in the panel's discussions,
// which package discussions implements over a table of the application's
// database. A user is their key as text, panel the panel's path as the
// discussions' own table has it, and a thread the ID of its first message, or
// "" for the discussions' emails.
//
// An application may implement one of its own. Halogen adds no method to it:
// what a later release asks of a store is an interface of its own, which a
// store may implement too.
type DiscussionMuteStore interface {
	// Mute mutes thread for user. Muting again changes nothing.
	Mute(ctx context.Context, user, panel, thread string) error
	// Unmute takes the mute of thread back.
	Unmute(ctx context.Context, user, panel, thread string) error
	// IsMuted reports whether user muted thread.
	IsMuted(ctx context.Context, user, panel, thread string) (bool, error)
	// Muted returns those of threads that user muted.
	Muted(ctx context.Context, user, panel string, threads []string) ([]string, error)
	// HasTable reports whether the database has the store's table.
	HasTable(ctx context.Context) (bool, error)
}

// DiscussionMutes lets each user mute a thread they wrote in, with a button on
// its first message, and turn the emails of DiscussionMail off on their
// profile, and keeps what they chose in store:
//
//	panel.Discussions(discussions.New[models.User]("halogen_discussion_messages")).
//		DiscussionMutes(discussions.NewMutes("halogen_discussion_mutes"))
//
// A mention notifies a user in a muted thread too, and the bell shows what
// the emails leave out.
func (p *Panel[U]) DiscussionMutes(store DiscussionMuteStore) *Panel[U] {
	p.engine.discussions.mutes = storeOrNone(store)

	return p
}

type discussionMailInput struct {
	Enabled bool `json:"enabled"`
}

func (d *panelDiscussions) switchesMail() bool {
	return d.store != nil && d.mutes != nil && len(d.mailed) > 0
}

func (p *panel) isMuted(ctx context.Context, user, thread string) (bool, error) {
	if p.discussions.mutes == nil {
		return false, nil
	}

	return p.discussions.mutes.IsMuted(ctx, user, p.rowsPath(), thread)
}

func (p *panel) muteThread(r *web.Request, resolve func() (*discussionContext, error)) *web.Response {
	discussed, err := resolve()
	if err != nil {
		return web.Fail(err)
	}
	if p.discussions.mutes == nil {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	stored, err := p.discussions.store.find(r, discussed.ref(p.rowsPath()), r.PathValue("message"))
	if err != nil {
		return web.Fail(err)
	}
	// A reply to a deleted message still notifies, so its thread can be muted too.
	if stored == nil || stored.parent != "" {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	write := p.discussions.mutes.Mute
	if r.Method == http.MethodDelete {
		write = p.discussions.mutes.Unmute
	}
	if err := write(r, auth.ID(r), p.rowsPath(), stored.id); err != nil {
		return web.Fail(err)
	}

	return noStore(web.NoContent())
}

func (p *panel) updateDiscussionMail(r *web.Request) *web.Response {
	var input discussionMailInput
	if err := r.ValidateInto(&input); err != nil {
		return web.Fail(err)
	}
	write := p.discussions.mutes.Mute
	if input.Enabled {
		write = p.discussions.mutes.Unmute
	}
	if err := write(r, auth.ID(r), p.rowsPath(), ""); err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

func (p *panel) profileDiscussionMail(r *web.Request, pg *schemaPage, props *pages.PagesShow) error {
	if !props.IsProfile || !p.discussions.switchesMail() {
		return nil
	}
	muted, err := p.isMuted(r, auth.ID(r), "")
	if err != nil {
		return err
	}
	props.DiscussionMail = schema.NewNullable(schema.DiscussionMailState{
		Enabled: !muted,
		URL:     p.ownURL(r, p.base(r)+"/"+pg.path()+"/discussion-mail"),
	})

	return nil
}
