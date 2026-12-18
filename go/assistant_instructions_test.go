package halogen

import (
	"encoding/json/v2"
	"os"
	"testing"
)

func TestTheInstructionsAreTheEditionsSharedOnes(t *testing.T) {
	data, err := os.ReadFile("../conformance/assistant/instructions.json")
	if err != nil {
		t.Fatal(err)
	}
	var shared struct {
		Instructions string `json:"instructions"`
	}
	if err := json.Unmarshal(data, &shared); err != nil {
		t.Fatal(err)
	}
	if ownInstructions != shared.Instructions {
		t.Errorf("the instructions are\n%s\nand the shared ones\n%s", ownInstructions, shared.Instructions)
	}
}
