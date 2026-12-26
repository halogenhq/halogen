package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"os"
	"slices"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
)

func sharedCases[T any](t *testing.T, file string) []T {
	t.Helper()
	data, err := os.ReadFile("../conformance/assistant/" + file)
	if err != nil {
		t.Fatal(err)
	}
	var shared struct {
		Cases []T `json:"cases"`
	}
	if err := json.Unmarshal(data, &shared); err != nil {
		t.Fatal(err)
	}

	return shared.Cases
}

func TestTheInstructionsAreTheSharedOnes(t *testing.T) {
	type told struct {
		Tools        []string `json:"tools"`
		Instructions string   `json:"instructions"`
	}
	for _, shared := range sharedCases[told](t, "instructions.json") {
		writes := slices.ContainsFunc(aiTools, func(tool aiTool) bool { return tool.writes() && slices.Contains(shared.Tools, tool.name) })
		if own := ownInstructions(writes); own != shared.Instructions {
			t.Errorf("the instructions are\n%s\nand the shared ones\n%s", own, shared.Instructions)
		}
	}
}

func TestTheScreensToolIsTheSharedOne(t *testing.T) {
	type offered struct {
		Widgets []string `json:"widgets"`
		Tool    struct {
			Description string         `json:"description"`
			Parameters  jsontext.Value `json:"parameters"`
		} `json:"tool"`
	}
	for _, shared := range sharedCases[offered](t, "show-screen.json") {
		var widgets []bind.Widget
		for _, name := range shared.Widgets {
			widgets = append(widgets, bind.Widget{Name: name})
		}
		tool, err := screenTool(widgets)
		if err != nil {
			t.Fatal(err)
		}
		var want any
		if err := json.Unmarshal(shared.Tool.Parameters, &want); err != nil {
			t.Fatal(err)
		}
		parameters, err := json.Marshal(want, json.Deterministic(true))
		if err != nil {
			t.Fatal(err)
		}
		if tool.Description != shared.Tool.Description || string(tool.Parameters) != string(parameters) {
			t.Errorf("the tool is\n%s\n%s\nand the shared one\n%s\n%s", tool.Description, tool.Parameters, shared.Tool.Description, parameters)
		}
	}
}
