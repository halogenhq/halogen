package halogen

import (
	"encoding/json/jsontext"
	"io"
	"net/http"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func (pg *resourcePages[U]) footerStates(r *web.Request, action *bind.Action, record any) (map[string]schema.RecordActionState, error) {
	states := map[string]schema.RecordActionState{}
	for _, footer := range action.Footers {
		state, err := pg.actionState(r, footer, record)
		if err != nil {
			return nil, err
		}
		if state != nil {
			states[footer.Schema.Name] = *state
		}
	}

	return states, nil
}

// footerModal checks input with the parent's modal first, as the parent's run would.
func (pg *resourcePages[U]) footerModal(r *web.Request, footer *bind.Action, record any) (schema.ActionModal, error) {
	body := r.URL.Query().Get("input")
	if body == "" {
		body = "{}"
	}
	if !jsontext.Value(body).IsValid() {
		return schema.ActionModal{}, web.Errorf(http.StatusBadRequest, "Bad Request")
	}
	// The parent's modal reads its input from a body, as its run does.
	submitted := r.Clone(r.Context())
	submitted.Method, submitted.URL.RawQuery = http.MethodPost, ""
	submitted.Body, submitted.ContentLength = io.NopCloser(strings.NewReader(body)), int64(len(body))
	submitted.Header.Set("Content-Type", "application/json")
	parent, err := pg.prepare(builtRequest(submitted), footer.Parent)
	if err != nil {
		return schema.ActionModal{}, err
	}

	return footer.FooterModal(r, record, parent)
}
