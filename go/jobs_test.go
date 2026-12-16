package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"reflect"
	"slices"
	"strings"
	"testing"
)

// A deploy finds the jobs that the version before it queued by these names, and reads them by these members.
func TestTheQueuedJobsKeepTheirNamesAndTheMembersOfTheirPayloads(t *testing.T) {
	for _, test := range []struct {
		job           any
		name, members string
	}{
		{queuedRunChunk[storyUser]{}, "halogen.actions.queued:halogen.storyUser", "chunk run user"},
		{queuedRunFinished[storyUser]{}, "halogen.actions.queued.finished:halogen.storyUser", "run user"},
		{queuedRunFinish[storyUser]{Cancelled: true}, "halogen.actions.queued.finish:halogen.storyUser", "batch cancelled run user"},
		{exportPlan[storyUser]{}, "halogen.exports.plan:halogen.storyUser", "export user"},
		{exportRange[storyUser]{}, "halogen.exports.range:halogen.storyUser", "export range user"},
		{exportDone[storyUser]{}, "halogen.exports.done:halogen.storyUser", "export user"},
		{exportFinish[storyUser]{Abandoned: true}, "halogen.exports.finish:halogen.storyUser", "abandoned export user"},
		{importWorkflow[storyUser]{}, "halogen.import:halogen.storyUser", "import"},
		{importChunk[storyUser]{}, "halogen.imports.chunk:halogen.storyUser", "chunk import run user"},
		{importBatchFinished{}, "halogen.imports.batch-finished", "batch import run"},
		{SendDiscussionEmail[storyUser]{}, "halogen.discussions.email:halogen.storyUser", "delivery user"},
	} {
		var name string
		switch job := test.job.(type) {
		case interface{ JobName() string }:
			name = job.JobName()
		case interface{ WorkflowName() string }:
			name = job.WorkflowName()
		}
		if name != test.name {
			t.Errorf("%T is %s on the queue, not %s", test.job, name, test.name)
		}
		payload, err := json.Marshal(test.job)
		if err != nil {
			t.Fatal(err)
		}
		var members map[string]jsontext.Value
		if err := json.Unmarshal(payload, &members); err != nil {
			t.Fatal(err)
		}
		if got := strings.Join(slices.Sorted(maps.Keys(members)), " "); got != test.members {
			t.Errorf("%s's payload holds %s, not %s", test.name, got, test.members)
		}
		if user, ok := reflect.TypeOf(test.job).FieldByName("User"); ok && user.Type != reflect.TypeFor[string]() && user.Tag.Get("queue") != "model" {
			t.Errorf("%s's payload holds the whole user, not their key", test.name)
		}
	}
}
