package halogen

import (
	"cmp"
	"context"
	"errors"
	"net/http"
	"net/url"
	"path"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/inertia"
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

const (
	keptFilePurpose = "halogen.action.file"
	// A longer one isn't an extension.
	extensionLength = 10
)

// A keptFile is the file that a queued run made, on the panel's files disk. Encrypted, it is the token of the
// notification's action. Run is where it ran, and its Keys the record that it ran on alone.
type keptFile struct {
	Purpose    string    `json:"purpose"`
	Run        queuedRun `json:"run"`
	File       string    `json:"file"`
	Name       string    `json:"name"`
	IsOpenable bool      `json:"isOpenable,omitzero"`
}

// waitsForLink reports whether a run of action on a page leaves its file to a one-time link, which streams it. A queued
// run has no request to answer with a file, a relation manager's has no route of its own for the link, and a file that
// opens over the page is read and then downloaded, so the panel keeps those.
func (pg *resourcePages) waitsForLink(action *bind.Action) bool {
	return action.Downloads && !keepsFile(action, pg.manager != nil)
}

func keepsFile(action *bind.Action, inManager bool) bool {
	return action.Downloads && (isQueued(action) || action.Openable || inManager)
}

// keptFileAction returns the name of an action of the panel whose file the panel keeps, or "" without one.
func (p *panel) keptFileAction() string {
	var own, managed []bind.ActionItem
	for _, r := range p.resources {
		own = append(own, slices.Concat(r.resolved.actions.bound[:]...)...)
		if added := p.addedTo(r); added != nil {
			own = append(own, slices.Concat(added.actions[:]...)...)
		}
		for _, entry := range r.managers {
			for _, inner := range entry.manager.bound {
				managed = append(managed, slices.Concat(inner.resolved.actions.bound[:]...)...)
			}
		}
	}
	for _, page := range p.pages {
		own = append(own, page.boundHeader...)
	}
	for _, page := range p.customPages {
		own = append(own, page.bound...)
	}
	for _, dashboard := range p.dashboards {
		own = append(own, dashboard.boundActions...)
	}

	return cmp.Or(firstKept(bind.Actions(own), false), firstKept(bind.Actions(managed), true))
}

func firstKept(actions []*bind.Action, inManager bool) string {
	for _, action := range actions {
		if keepsFile(action, inManager) {
			return action.Schema.Name
		}
		if name := firstKept(action.Footers, inManager); name != "" {
			return name
		}
	}

	return ""
}

// The file lies apart from those of the place's exports, whose own route serves them.
func (o origin) keptFile(name string) string {
	return o.directory() + "/actions/" + name
}

// storeFile keeps the file of a run at the place at, and returns its name there, which holds when it was written.
func (p *panel) storeFile(ctx context.Context, at origin, file *bind.File) (string, error) {
	name := str.ULID() + "." + extensionOf(file.Name)

	return name, writeStored(ctx, p.files().Use(ctx), at.keptFile(name), file.Write)
}

func extensionOf(name string) string {
	extension := strings.ToLower(strings.TrimPrefix(path.Ext(name), "."))
	if extension == "" || len(extension) > extensionLength || !isAlphanumeric(extension) {
		return "bin"
	}

	return extension
}

// fileDetails returns what the browser opens or downloads of the file stored under file at the place at.
func (p *panel) fileDetails(ctx context.Context, at origin, file, name string, isOpenable bool) (schema.FileDetails, error) {
	details, err := p.files().Details(ctx, at.keptFile(file), name)
	if !isOpenable {
		details.Type, details.Viewer, details.URL = nil, "", nil
	}

	return details, err
}

// flashFile keeps the file of a run that result answers with, if any, for the page that the run goes back to.
func (pg *resourcePages) flashFile(r *web.Request, result *bind.Result, at origin) error {
	if result == nil || result.Download == nil {
		return nil
	}
	file := result.Download
	stored, err := pg.panel.storeFile(r, at, file)
	if err != nil {
		return err
	}
	details, err := pg.panel.fileDetails(r, at, stored, file.Name, file.IsOpenable)
	if err != nil {
		return err
	}
	inertia.Flash(r, "file", details)
	result.Download = nil

	return nil
}

// keepFile keeps the file of a queued run that result answers with, if any, for the run's notification.
func (run *queuedRun) keepFile(ctx context.Context, p *panel, result *bind.Result) (*keptFile, error) {
	if result == nil || result.Download == nil {
		return nil, nil
	}
	file := result.Download
	stored, err := p.storeFile(ctx, run.Origin, file)
	if err != nil {
		return nil, err
	}
	at := queuedRun{Origin: run.Origin, Parent: run.Parent, ParentKey: run.ParentKey, Nested: run.Nested, Action: run.Action, Kind: run.Kind}
	if run.Kind == queuedRecord {
		at.Keys = run.Keys
	}

	return &keptFile{Purpose: keptFilePurpose, Run: at, File: stored, Name: file.Name, IsOpenable: file.IsOpenable}, nil
}

// action returns the action that offers the file under the notification of its run.
func (f *keptFile) action(ctx context.Context, p *panel) (*NotificationAction, error) {
	label := "files.viewer.download"
	if f.IsOpenable {
		label = "actions.queued.open"
	}
	token, err := crypt.Encrypt(ctx, f)
	if err != nil {
		return nil, err
	}
	link, err := urls.Route(ctx, p.routeName("queued-runs", "files"), origin{Tenant: f.Run.Origin.Tenant}.routeParams()...)
	if err != nil {
		return nil, err
	}

	return NewNotificationAction(p.trans(ctx, label, nil)).RunURL(link + "?file=" + url.QueryEscape(token)).MarkAsRead(), nil
}

// openKeptFile answers the action of a queued run's notification: its page then opens the file or downloads it.
func (p *panel) openKeptFile(r *web.Request) *web.Response {
	kept, err := crypt.Decrypt[keptFile](r, r.URL.Query().Get("file"))
	at := kept.Run.Origin
	if err != nil || kept.Purpose != keptFilePurpose || at.Owner != auth.ID(r) || at.workplace() != originOf(r, p, "").workplace() {
		return web.Abort(http.StatusNotFound)
	}
	if err := p.reachesFile(r, &kept.Run); err != nil {
		return web.Fail(err)
	}
	id, _, _ := strings.Cut(kept.File, ".")
	if !p.isExpired(r, id) {
		details, err := p.fileDetails(r, at, kept.File, kept.Name, kept.IsOpenable)
		if err != nil {
			return web.Fail(err)
		}
		if details.DownloadURL != nil {
			inertia.Flash(r, "file", details)
			return web.Back()
		}
	}
	NewNotification(p.expiredMessage(r)).Status(schema.StatusDanger).send(r)

	return web.Back()
}

// reachesFile checks the user's access to what the run ran on: the record that they ran it on alone, where the policy has
// a View, or else the place. The action itself isn't asked again: a run often leaves its record in a state that the
// action doesn't take, and so does Update, which stands for a View that the policy lacks.
func (p *panel) reachesFile(r *web.Request, run *queuedRun) error {
	if run.Kind == queuedPage {
		_, allows, _, ok := p.headerAction(run.Origin.Resource, run.Action)
		if !ok {
			return web.Errorf(http.StatusNotFound, "Not Found")
		}
		return allows(r)
	}
	r.SetPathValue("record", run.Origin.Record)
	r.SetPathValue("parent", run.Origin.Parent)
	pages, err := p.pagesOf(r, run)
	if err != nil || run.Origin.Relation != "" {
		return err
	}
	if policy := pages.resource.policy; run.Kind != queuedRecord || policy.view == nil && policy.guestView == nil {
		return pages.resource.authorizeViewAny(r)
	}
	record, err := pages.resource.find(r, run.Keys[0])
	if err != nil {
		return err
	}

	return pages.resource.authorize(r, schema.RecordAbilityView, record)
}

var errUndeclaredDownload = errors.New("the action answered with a download: set Downloads in its definition")
