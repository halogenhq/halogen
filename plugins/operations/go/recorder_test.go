package operations

import (
	"testing"
	"time"
)

func TestTwoPanelsShareTheShorterTimeAndTheNamesLeftOut(t *testing.T) {
	kept := &recorder{}
	if kept.keepsJob("tests.send-reminder") {
		t.Error("a job is kept before a panel asks")
	}
	kept.keepJobs(keptJobs, nil)
	kept.keepJobs(48*time.Hour, []string{"tests.count-view"})
	kept.keepJobs(4*keptJobs, nil)
	if kept.retention != 48*time.Hour {
		t.Errorf("the finished jobs stay for %s", kept.retention)
	}
	for name, want := range map[string]bool{
		"tests.send-reminder":         true,
		"tests.count-view":            false,
		"halogen.actions.queued:User": false,
		"halogen.exports.plan:User":   true,
	} {
		if got := kept.keepsJob(name); got != want {
			t.Errorf("keepsJob(%q) is %t", name, got)
		}
	}
}
