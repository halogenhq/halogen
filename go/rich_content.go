package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

type resourceEditors interface {
	editorContent(field string) (*bind.Content, bool)
	fieldAccess(ctx context.Context) (bind.Access, error)
}

func (r *Resource[M, U]) editorContent(field string) (*bind.Content, bool) {
	for _, input := range r.inputs {
		if input.Field.Column == field && input.Content != nil {
			return input.Content, true
		}
	}

	return nil, false
}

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
	canList, err := isAllowed(pg.resource.authorizeViewAny(r))
	if err != nil {
		return nil, err
	}
	canCreate, err := isAllowed(pg.resource.authorizeCreate(r))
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
	found, err := content.Mentions.Records.Options(r, boundQuery(r, optionsQuery{
		Search:  strings.TrimSpace(r.URL.Query().Get("search")),
		Related: related,
	}))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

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

// An option form's edit shares the route's shape.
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

	return web.JSON(schema.RichEditorBlockForm{Heading: block.BlockLabel(), Form: form, IconNodes: icons.Of(form)})
}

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

// The form's rules don't run: a block that the content holds keeps its preview once its meetup has started.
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
