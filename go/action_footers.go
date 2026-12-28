package halogen

import (
	"encoding/json/jsontext"
	"net/http"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

func (pg *resourcePages) footerStates(r *web.Request, action *bind.Action, record any) (map[string]schema.RecordActionState, error) {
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
func (pg *resourcePages) footerModal(r *web.Request, footer *bind.Action, record any) (schema.ActionModal, error) {
	input := jsontext.Value(r.URL.Query().Get("input"))
	if len(input) > 0 && !input.IsValid() {
		return schema.ActionModal{}, web.Errorf(http.StatusBadRequest, "Bad Request")
	}
	values, err := validate.Members(input)
	if err != nil {
		return schema.ActionModal{}, err
	}
	parent, err := pg.prepare(r, actionRun{action: footer.Parent, values: values, confirmed: true})
	if err != nil {
		return schema.ActionModal{}, err
	}

	return footer.FooterModal(r, record, parent.input)
}
