package table_test

import (
	"strings"
	"testing"
	"time"

	"go.laravel.com/broadcast"

	"halogenhq.dev/halogen/table"
)

// storyFiled is a host's event that a reporter's story arrived from the
// website, which a list of stories follows.
type storyFiled struct{}

func (storyFiled) BroadcastOn() []broadcast.Channel { return nil }

func TestAPollingToggleNeedsAPoll(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Poll(30 * time.Second).PollingToggle()
	})
	if err != nil {
		t.Fatal(err)
	}
	if bound.Schema.PollingToggle == nil || !*bound.Schema.PollingToggle || *bound.Schema.PollingInterval != 30000 {
		t.Errorf("the table polls %v with the toggle %v", bound.Schema.PollingInterval, bound.Schema.PollingToggle)
	}

	_, err = bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).PollingToggle()
	})
	if err == nil || !strings.Contains(err.Error(), "the table's PollingToggle toggles nothing: add Poll to the table") {
		t.Errorf("a toggle without a poll binds with %v", err)
	}
}

func TestAListThatRefreshesAtOnceSaysSoAndKeepsTheEventsItFollows(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).AutoRefresh().LiveOnChannel[storyFiled]("stories.{tenant}")
	})
	if err != nil {
		t.Fatal(err)
	}
	if bound.Schema.Live == nil || bound.Schema.Live.Auto == nil || !*bound.Schema.Live.Auto {
		t.Errorf("the table's live is %+v", bound.Schema.Live)
	}
	if len(bound.LiveEvents) != 1 || bound.LiveEvents[0].Channel != "stories.{tenant}" || broadcast.EventName(bound.LiveEvents[0].Event) != "storyFiled" {
		t.Errorf("the table follows %+v", bound.LiveEvents)
	}

	bound, err = bindTable(t, func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title)) })
	if err != nil {
		t.Fatal(err)
	}
	if bound.Schema.Live != nil || bound.Schema.PollingToggle != nil {
		t.Errorf("a table that sets neither sends %+v and %v", bound.Schema.Live, bound.Schema.PollingToggle)
	}
}
