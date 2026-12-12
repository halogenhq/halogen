package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// resourceEditors is a resource whose form's rich editors search their
// mentions and insert their custom blocks through the resource's routes.
type resourceEditors interface {
	// editorContent returns the content of the form's editor field.
	editorContent(field string) (*bind.Content, bool)
	fieldAccess(ctx context.Context) (bind.Access, error)
}

// editorContent returns the content of the form's editor field.
func (r *Resource[M, U]) editorContent(field string) (*bind.Content, bool) {
	for _, input := range r.inputs {
		if input.Field.Column == field && input.Content != nil {
			return input.Content, true
		}
	}

	return nil, false
}

// editor returns the content of the editor that the request's field names,
// which the user sees and may use: a 403 when the field is hidden from them
// or the resource's policy allows them neither to list nor to create its
// records, and a 404 without such an editor.
func (pg *resourcePages[U]) editor(r *web.Request) (*bind.Content, error) {
	editors, ok := pg.resource.(resourceEditors)
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	field := r.PathValue("field")
	access, err := editors.fieldAccess(r)
	if err != nil {
		return nil, err
	}
	if access.IsHidden(field) {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	canList, err := isAllowed(pg.resource.AuthorizeViewAny(r))
	if err != nil {
		return nil, err
	}
	canCreate, err := isAllowed(pg.resource.AuthorizeCreate(r))
	if err != nil {
		return nil, err
	}
	if !canList && !canCreate {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	content, ok := editors.editorContent(field)
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return content, nil
}

// editorMentions answers GET {resource}/fields/{field}/mentions?search=ann
// with the records that a rich editor's mentions offer, [{ "value",
// "label" }]: those of the mentioned model's resource in the panel, in its
// scope, whose searched columns contain the search. Its policy must let the
// user list them, or it is a 403, as it is without such a resource.
func (pg *resourcePages[U]) editorMentions(r *web.Request) *web.Response {
	content, err := pg.editor(r)
	if err != nil {
		return web.Fail(err)
	}
	if content.Mentions == nil {
		return web.Abort(http.StatusNotFound)
	}
	related, err := pg.related(r, content.Mentions.Model)
	if err != nil {
		return web.Fail(err)
	}
	found, err := content.Mentions.Records.Options(r, boundQuery(r, OptionsQuery{
		Search:  strings.TrimSpace(r.URL.Query().Get("search")),
		Related: related,
	}))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

// editorBlock returns the custom block of the request's editor whose ID is
// id: a 404 when the editor doesn't declare it.
func (pg *resourcePages[U]) editorBlock(r *web.Request, id string) (bind.EditorBlock, error) {
	content, err := pg.editor(r)
	if err != nil {
		return nil, err
	}
	block, ok := content.Block(id)
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return block, nil
}

// fieldForm answers GET {resource}/fields/{field}/blocks/{block} with the
// custom block's modal, its label and its form, and any other GET of that
// shape as an option form's edit, which shares the route.
func (pg *resourcePages[U]) fieldForm(r *web.Request) *web.Response {
	if r.PathValue("form") != "blocks" {
		return pg.optionFormEdit(r)
	}
	block, err := pg.editorBlock(r, r.PathValue("key"))
	if err != nil {
		return web.Fail(err)
	}
	form, err := block.BlockForm(r)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(schema.RichEditorBlockForm{Heading: block.BlockLabel(), Form: form})
}

// blockPreview answers POST {resource}/fields/{field}/blocks/{block} with
// the form's values: it validates them with the form's rules, a 422 with
// the errors by field when they fail, and answers the config that the
// content stores and the HTML that the editor shows.
func (pg *resourcePages[U]) blockPreview(r *web.Request) *web.Response {
	block, err := pg.editorBlock(r, r.PathValue("block"))
	if err != nil {
		return web.Fail(err)
	}
	config, err := block.BlockConfig(r)
	if err != nil {
		return web.Fail(err)
	}

	return previewBlock(r, block, config)
}

// storedBlockPreview answers POST
// {resource}/fields/{field}/blocks/{block}/preview with the config of a
// block that the content holds: the config as a save keeps it and the HTML
// that the editor shows. The form's rules check a block as the user inserts
// it, so the config skips them, and a meetup card keeps its preview once
// its meetup has started. A config that doesn't decode into the block is a
// 422.
func (pg *resourcePages[U]) storedBlockPreview(r *web.Request) *web.Response {
	block, err := pg.editorBlock(r, r.PathValue("block"))
	if err != nil {
		return web.Fail(err)
	}
	body, err := r.Bind[map[string]any]()
	if err != nil {
		return web.Fail(err)
	}
	sent, err := json.Marshal(body)
	if err != nil {
		return web.Fail(err)
	}
	config, ok := block.Config(sent)
	if !ok {
		return web.Abort(http.StatusUnprocessableEntity)
	}

	return previewBlock(r, block, config)
}

// previewBlock answers the config of block and its preview.
func previewBlock(ctx context.Context, block bind.EditorBlock, config jsontext.Value) *web.Response {
	preview, err := block.Preview(ctx, config)
	if err != nil {
		return web.Fail(err)
	}
	answer := schema.RichEditorBlockPreview{Preview: preview}
	if err := json.Unmarshal(config, &answer.Config); err != nil {
		return web.Fail(err)
	}

	return web.JSON(answer)
}
