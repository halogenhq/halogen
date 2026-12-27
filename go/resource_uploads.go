package halogen

import (
	"context"
	"net/http"
	"net/url"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

func pagePath(ctx context.Context, fallback string) string {
	if frame, ok := ctx.Value(recordFrameKey{}).(recordFrame); ok {
		return frame.path
	}
	return fallback
}

func (p *panel) recordUpload(r *web.Request, path, field string) (bind.Input, files.Target, error) {
	denied := web.Errorf(http.StatusNotFound, "Not Found")
	owner, key, slug, ok := cutRecordPath(path)
	if !ok {
		return bind.Input{}, "", denied
	}
	resource, err := p.resourceAt(r, owner)
	if err != nil {
		return bind.Input{}, "", err
	}
	pg := &resourcePages{panel: p, resource: resource}
	page, req, err := pg.formOnRecord(r, key, slug)
	if err != nil {
		return bind.Input{}, "", err
	}
	input, err := page.uploadField(req, field)
	return input, files.PageTarget(path), err
}

// managerUpload checks what the Create or the Edit of the manager's row would, whose save looks for the token under the
// related resource's slug.
func (p *panel) managerUpload(r *web.Request, owner, relation string, sent uploadRequest) (bind.Input, files.Target, error) {
	denied := web.Errorf(http.StatusNotFound, "Not Found")
	path, key, _, ok := cutRecordPath(owner)
	// The actions of a manager take no file.
	if !ok || sent.Action != "" {
		return bind.Input{}, "", denied
	}
	resource, err := p.resourceAt(r, path)
	if err != nil {
		return bind.Input{}, "", err
	}
	pg := &resourcePages{panel: p, resource: resource}
	r.SetPathValue("record", key)
	r.SetPathValue("relation", relation)
	mp, err := pg.bindForms(r)
	if err != nil {
		return bind.Input{}, "", err
	}
	if sent.Record == "" {
		_, err = mp.offersHeader(r, string(bind.BuiltinCreate))
	} else {
		var action *bind.Action
		if action, err = mp.offersRow(bind.BuiltinEdit); err == nil {
			_, err = mp.findShowing(r, action, sent.Record)
		}
	}
	if err != nil {
		return bind.Input{}, "", err
	}
	input, err := formUploadField(r, mp.resource, sent)

	return input, files.ResourceTarget(mp.resource.Labels().Slug), err
}

// cutRecordPath cuts posts/12/seo-preview into the resource's path, the record's key and what is under the record.
func cutRecordPath(path string) (resource, key, under string, ok bool) {
	at := strings.LastIndex(path, "/")
	if at < 0 {
		return "", "", "", false
	}
	rest, under := path[:at], path[at+1:]
	if at = strings.LastIndex(rest, "/"); at < 0 {
		return "", "", "", false
	}
	key, err := url.PathUnescape(rest[at+1:])

	return rest[:at], key, under, err == nil && at > 0 && key != "" && under != ""
}

// cutManagerPath cuts customers/12/relations/documents into customers/12/relations and the relation's name.
func cutManagerPath(path string) (owner, relation string, ok bool) {
	at := strings.LastIndex(path, "/")
	if at < 0 || !strings.HasSuffix(path[:at], "/relations") {
		return "", "", false
	}
	relation, err := url.PathUnescape(path[at+1:])

	return path[:at], relation, err == nil
}

func (pg *resourcePages) formOnRecord(r *web.Request, key, slug string) (*recordPage, *web.Request, error) {
	page := pg.recordPageAt(slug)
	if page == nil {
		return nil, nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	record, err := pg.resource.find(r, key)
	if err != nil {
		return nil, nil, err
	}
	if err := pg.resource.authorize(r, schema.RecordAbilityView, record); err != nil {
		return nil, nil, err
	}
	if err := pg.resource.outsideTrash(record); err != nil {
		return nil, nil, err
	}
	frame := recordFrame{resource: pg.resource}
	r = r.WithContext(context.WithValue(r.Context(), recordFrameKey{}, frame))
	return page, onRecord(r, record), nil
}

func (pg *resourcePages) recordOptions(r *web.Request) *web.Response {
	bound, err := pg.resolve(r)
	if err != nil {
		return web.Fail(err)
	}
	page, r, err := bound.formOnRecord(r, r.PathValue("record"), r.PathValue("page"))
	if err != nil {
		return web.Fail(err)
	}

	return page.options(pg.panel, r)
}
