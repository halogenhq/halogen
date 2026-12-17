package halogentest

import (
	"fmt"
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/testhook"
)

// AssertIconSetConforms fails the test with every way that set breaks the
// rules of an icon set that a panel's Register refuses, and with each place
// where a panel shows an icon of its own that the set gives no icon that it
// draws, as a set that a module publishes and the plugin directory lists
// gives every place one:
//
//	func TestTheIconSetConforms(t *testing.T) {
//		halogentest.AssertIconSetConforms(t, phosphoricons.New())
//	}
func AssertIconSetConforms(t testing.TB, set *halogen.IconSet) {
	t.Helper()
	read := testhook.IconSetOf(set)
	if problems := iconSetProblems(read); len(problems) > 0 {
		t.Fatalf("the icon set %s doesn't conform:\n- %s", read.ID, strings.Join(problems, "\n- "))
	}
}

func iconSetProblems(read testhook.IconSet) []string {
	drawn, problems := icons.ReadSet(read.ID, read.Drawings, read.Icons)
	messages := make([]string, 0, len(problems))
	for _, problem := range problems {
		messages = append(messages, problem.Message)
	}
	for _, alias := range drawn.Uncovered(read.Icons) {
		// The rules name a custom icon that it doesn't draw.
		if !strings.HasPrefix(string(read.Icons[alias]), "custom:") {
			messages = append(messages, fmt.Sprintf("it gives %s no icon that it draws: give it one of its own with Icons", alias))
		}
	}

	return messages
}
