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
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

func (r *resource) editorContent(field string, operation schema.Operation) (*bind.Content, bool) {
	edits := func(input bind.Input) bool { return input.Content != nil }
	input, ok := bind.InputAt(r.resolved.inputs, field, edits, bind.ShownOn(operation))

	return input.Content, ok && edits(input)
}

func (pg *resourcePages) editor(r *web.Request) (*bind.Content, error) {
	field := r.PathValue("field")
	access, err := pg.resource.fieldAccess(r)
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
	content, ok := pg.resource.editorContent(field, operationOf(r))
	if !ok {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return content, nil
}

func (pg *resourcePages) editorMentions(r *web.Request) *web.Response {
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

func (pg *resourcePages) editorBlock(r *web.Request, id string) (bind.EditorBlock, error) {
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
func (pg *resourcePages) fieldForm(r *web.Request) *web.Response {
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

	return web.JSON(schema.RichEditorBlockForm{Heading: block.BlockLabel().Message(r), Form: form, IconNodes: icons.Of(form)})
}

func (pg *resourcePages) blockPreview(r *web.Request) *web.Response {
	block, err := pg.editorBlock(r, r.PathValue("block"))
	if err != nil {
		return web.Fail(err)
	}
	values, err := validate.Values(r)
	if err != nil {
		return web.Fail(err)
	}
	config, err := block.BlockConfig(r, values)
	if err != nil {
		return web.Fail(err)
	}

	return previewBlock(r, block, config)
}

// The form's rules don't run: a block that the content holds keeps its preview once its meetup has started.
func (pg *resourcePages) storedBlockPreview(r *web.Request) *web.Response {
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
