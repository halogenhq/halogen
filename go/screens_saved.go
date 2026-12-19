package halogen

import (
	"cmp"
	"encoding/json/v2"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"

	"go.laravel.com/auth"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// screensServe lets the user at the saved screens: whoever may open the assistant, whether a provider serves it now
// or not, but an impersonator.
func (p *panel) screensServe(r *web.Request) error {
	settings := p.ai.assistant
	notFound := web.Errorf(http.StatusNotFound, "Not Found")
	if settings == nil || p.ai.screens == nil {
		return notFound
	}
	if r.HasSession() && r.Session().Has(accountsession.ImpersonatorKey) {
		return notFound
	}
	if settings.VisibleFor != nil && settings.VisibleFor.Check(r) != nil {
		return notFound
	}

	return nil
}

func (p *panel) canShareScreens(r *web.Request) bool {
	share := p.ai.assistant.ShareScreens

	return share != nil && share.Check(r) == nil
}

func (p *panel) screenURL(r *web.Request, id string) string {
	return p.base(r) + "/screens/" + id
}

// screenToast flashes the toast of a write to a saved screen, which the page that the write redirects to shows.
func (p *panel) screenToast(r *web.Request, key string) error {
	return NewNotification(p.trans(r, key, nil)).Status(schema.StatusSuccess).Send(r)
}

// savedScreenOf is saved as its viewer, the user on r, sees it, with its owner's name when it is another's.
func (p *panel) savedScreenOf(r *web.Request, saved assistant.SavedScreen) schema.SavedScreen {
	shown := schema.SavedScreen{
		ID: saved.ID, Title: saved.Title, URL: p.screenURL(r, saved.ID), UpdatedAt: saved.UpdatedAt.UTC().Format(time.RFC3339),
		IsOwn: saved.UserID == auth.ID(r), Shared: saved.Shared, Pinned: saved.Pinned,
	}
	var screen schema.Screen
	if json.Unmarshal(saved.Screen, &screen) == nil {
		shown.Description = screen.Description
	}
	if saved.UserID != auth.ID(r) {
		if owner, err := p.users.Find(r, saved.UserID); err == nil && owner != nil {
			if user, err := p.discussionUser(r, owner); err == nil {
				shown.Owner = &user
			}
		}
	}

	return shown
}

func (p *panel) indexScreens(r *web.Request) *web.Response {
	if err := p.screensServe(r); err != nil {
		return web.Fail(err)
	}
	found, err := p.ai.screens.List(r, auth.ID(r), p.conversationPlace(r))
	if err != nil {
		return web.Fail(err)
	}
	// The user's own, then those that others share, each in title order.
	slices.SortStableFunc(found, func(a, b assistant.SavedScreen) int {
		return cmp.Compare(ownLast(a.UserID != auth.ID(r)), ownLast(b.UserID != auth.ID(r)))
	})
	shown := make([]schema.SavedScreen, len(found))
	for i, saved := range found {
		shown[i] = p.savedScreenOf(r, saved)
	}

	return pages.Render(pages.ScreensIndex{Screens: shown}, nil)
}

func ownLast(another bool) int {
	if another {
		return 1
	}

	return 0
}

// visibleScreen is the screen that the request names, the user's or one that another shared in the request's place,
// or a 404.
func (p *panel) visibleScreen(r *web.Request) (assistant.SavedScreen, error) {
	if err := p.screensServe(r); err != nil {
		return assistant.SavedScreen{}, err
	}
	saved, found, err := p.ai.screens.Find(r, auth.ID(r), p.conversationPlace(r), r.PathValue("screen"))
	if err == nil && !found {
		err = web.Errorf(http.StatusNotFound, "Not Found")
	}

	return saved, err
}

// ownScreen is the screen that the request names as visibleScreen finds it, and a 403 when it is another's.
func (p *panel) ownScreen(r *web.Request) (assistant.SavedScreen, error) {
	saved, err := p.visibleScreen(r)
	if err == nil && saved.UserID != auth.ID(r) {
		err = web.Errorf(http.StatusForbidden, "Only its owner changes a screen: save a copy.")
	}

	return saved, err
}

func (p *panel) showScreen(r *web.Request) *web.Response {
	saved, err := p.visibleScreen(r)
	if err != nil {
		return web.Fail(err)
	}
	var screen schema.Screen
	if err := json.Unmarshal(saved.Screen, &screen); err != nil {
		return web.Fail(err)
	}
	base := p.screenURL(r, saved.ID)
	parts, _ := p.screenToolbox(r, "screen:"+saved.ID).resolveScreen(r, screen, base)
	view := schema.ScreenView{Title: saved.Title, Description: screen.Description, URL: new(base), Parts: make([]schema.ScreenPartView, len(parts))}
	for i, part := range parts {
		view.Parts[i] = p.seenPart(r, part)
	}
	shown := p.savedScreenOf(r, saved)

	return pages.Render(pages.ScreensShow{Saved: &shown, View: view}, nil)
}

func (p *panel) showScreenPart(r *web.Request) *web.Response {
	saved, err := p.visibleScreen(r)
	if err != nil {
		return web.Fail(err)
	}
	var screen schema.Screen
	if err := json.Unmarshal(saved.Screen, &screen); err != nil {
		return web.Fail(err)
	}
	index, err := strconv.Atoi(r.PathValue("part"))
	if err != nil || index < 0 || index >= len(screen.Parts) {
		return web.Abort(http.StatusNotFound)
	}
	part := p.screenToolbox(r, "screen:"+saved.ID).resolvePart(r, screen.Parts[index])
	if len(part.faults) > 0 || part.data == nil {
		return web.Abort(http.StatusNotFound)
	}
	data, err := part.data(r)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(data)
}

// savedWrite is the body of a save or a change: what the browser sends, never a screen of its own.
type savedWrite struct {
	Source *schema.ScreenSource         `json:"source,omitzero"`
	Copy   *string                      `json:"copy,omitzero"`
	Title  validation.Sometimes[string] `json:"title,omitzero"`
	Shared *bool                        `json:"shared,omitzero"`
	Pinned *bool                        `json:"pinned,omitzero"`
}

func (w savedWrite) check(creating bool) error {
	var invalid validation.Errors
	switch {
	case creating && w.Source == nil && w.Copy == nil:
		invalid.Add("source", "Name the call whose screen to save, or the screen to copy.")
	case w.Source != nil && w.Copy != nil:
		invalid.Add("copy", "Save a call's screen or copy a screen, not both.")
	case !creating && w.Copy != nil:
		invalid.Add("copy", "A copy is a new screen: save it.")
	}
	// A blank title reaches the handler as null, which is present too.
	if title, given := w.Title.Get(); given {
		if count := utf8.RuneCountInString(strings.TrimSpace(title)); count == 0 || count > maxScreenTitle {
			invalid.Add("title", "A screen's title has 1 to 120 characters.")
		}
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

// sharing refuses a write that leaves a screen shared, from a user whom ShareScreensFor doesn't allow: a share, and a
// new title, screen or pin of a screen that the team sees, which they shared before they lost the ability. A
// withdrawal, and a change of a private screen, take no ability.
func (p *panel) sharing(r *web.Request, w savedWrite, shared bool) error {
	if w.Shared != nil {
		shared = *w.Shared
	}
	if shared && !p.canShareScreens(r) {
		return web.Errorf(http.StatusForbidden, "You may not share screens with the team.")
	}

	return nil
}

func (p *panel) storeScreen(r *web.Request) *web.Response {
	if err := p.screensServe(r); err != nil {
		return web.Fail(err)
	}
	asked, err := r.Bind[savedWrite]()
	if err == nil {
		err = asked.check(true)
	}
	if err == nil {
		err = p.sharing(r, asked, false)
	}
	if err != nil {
		return web.Fail(err)
	}
	place := p.conversationPlace(r)
	var title string
	var kept []byte
	if asked.Copy != nil {
		original, found, err := p.ai.screens.Find(r, auth.ID(r), place, *asked.Copy)
		if err == nil && !found {
			err = web.Errorf(http.StatusNotFound, "Not Found")
		}
		if err != nil {
			return web.Fail(err)
		}
		title, kept = original.Title, original.Screen
		asked.Shared, asked.Pinned = nil, nil
	} else {
		screen, err := p.sourceScreen(r, *asked.Source)
		if err != nil {
			return web.Fail(err)
		}
		if kept, err = json.Marshal(screen); err != nil {
			return web.Fail(err)
		}
		title = screen.Title
	}
	if given, ok := asked.Title.Get(); ok {
		title = strings.TrimSpace(given)
	}
	saved, err := p.ai.screens.Save(r, auth.ID(r), place, title, kept)
	if err == nil && (asked.Shared != nil || asked.Pinned != nil) {
		_, err = p.ai.screens.Change(r, auth.ID(r), place, saved.ID, assistant.ScreenChanges{Shared: asked.Shared, Pinned: asked.Pinned})
	}
	if err == nil {
		err = p.screenToast(r, "screens.saved")
	}
	if err != nil {
		return web.Fail(err)
	}

	return web.Redirect(p.screenURL(r, saved.ID))
}

// sourceScreen is the screen that a call of one of the user's conversations composed.
func (p *panel) sourceScreen(r *web.Request, source schema.ScreenSource) (schema.Screen, error) {
	if p.ai.conversations == nil {
		return schema.Screen{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	conversation, found, err := p.ai.conversations.Find(r, auth.ID(r), p.conversationPlace(r), source.ConversationID)
	if err == nil && !found {
		err = web.Errorf(http.StatusNotFound, "Not Found")
	}
	if err != nil {
		return schema.Screen{}, err
	}

	return p.calledScreen(r, conversation.ID, source.ToolCallID)
}

func (p *panel) updateScreen(r *web.Request) *web.Response {
	saved, err := p.ownScreen(r)
	if err != nil {
		return web.Fail(err)
	}
	asked, err := r.Bind[savedWrite]()
	if err == nil {
		err = asked.check(false)
	}
	if err == nil {
		err = p.sharing(r, asked, saved.Shared)
	}
	if err != nil {
		return web.Fail(err)
	}
	changes := assistant.ScreenChanges{Shared: asked.Shared, Pinned: asked.Pinned}
	if given, ok := asked.Title.Get(); ok {
		changes.Title = new(strings.TrimSpace(given))
	}
	if asked.Source != nil {
		screen, err := p.sourceScreen(r, *asked.Source)
		if err != nil {
			return web.Fail(err)
		}
		if changes.Screen, err = json.Marshal(screen); err != nil {
			return web.Fail(err)
		}
	}
	if _, err := p.ai.screens.Change(r, auth.ID(r), p.conversationPlace(r), saved.ID, changes); err != nil {
		return web.Fail(err)
	}
	key := "screens.saved"
	if asked.Source != nil {
		key = "screens.replaced"
	}
	if err := p.screenToast(r, key); err != nil {
		return web.Fail(err)
	}

	return web.Redirect(p.screenURL(r, saved.ID)).WithStatus(http.StatusSeeOther)
}

func (p *panel) destroyScreen(r *web.Request) *web.Response {
	saved, err := p.ownScreen(r)
	if err != nil {
		return web.Fail(err)
	}
	if _, err := p.ai.screens.Delete(r, auth.ID(r), p.conversationPlace(r), saved.ID); err != nil {
		return web.Fail(err)
	}
	if err := p.screenToast(r, "screens.deleted"); err != nil {
		return web.Fail(err)
	}

	return web.Redirect(p.base(r) + "/screens").WithStatus(http.StatusSeeOther)
}
