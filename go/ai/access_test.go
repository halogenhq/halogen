package ai

import "testing"

type schedule struct {
	PublishOn *string `json:"publish_on"`
}

type scheduleForAgents struct {
	Day string `json:"day"`
}

func TestAnActionsToolTakesItsOwnInputAndGivesTheModals(t *testing.T) {
	tool := NewActionTool().Input(func(in scheduleForAgents) schedule {
		return schedule{PublishOn: new(in.Day + "T09:00:00Z")}
	})

	modal, err := tool.input.Decode([]byte(`{"day":"2027-01-05"}`))
	if err != nil || string(modal) != `{"publish_on":"2027-01-05T09:00:00Z"}` {
		t.Errorf("the modal takes %s, %v", modal, err)
	}
	if _, err := tool.input.Decode([]byte(`{"publish_on":"2027-01-05T09:00:00Z"}`)); err == nil {
		t.Error("the tool takes the modal's member, which its input doesn't declare")
	}
}
