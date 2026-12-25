package assistantstream

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestARunWritesTheChunksAndKeepsTheMessageOfEachStreamCase(t *testing.T) {
	files, err := filepath.Glob("../../../conformance/assistant/streams/*.json")
	if err != nil {
		t.Fatal(err)
	}
	canonical := func(value any) string {
		encoded, err := json.Marshal(value)
		if err != nil {
			t.Fatal(err)
		}
		text := jsontext.Value(encoded)
		if err := text.Canonicalize(); err != nil {
			t.Fatal(err)
		}

		return string(text)
	}
	for _, file := range files {
		if filepath.Base(file) == "case.schema.json" {
			continue
		}
		t.Run(strings.TrimSuffix(filepath.Base(file), ".json"), func(t *testing.T) {
			data, err := os.ReadFile(file)
			if err != nil {
				t.Fatal(err)
			}
			var streamCase struct {
				Events  []Event                    `json:"events"`
				Chunks  []jsontext.Value           `json:"chunks"`
				Message schema.ConversationMessage `json:"message"`
			}
			if err := json.Unmarshal(data, &streamCase); err != nil {
				t.Fatal(err)
			}
			var stream Chunker
			var built Answer
			chunks := []schema.MessageChunk{}
			for _, event := range streamCase.Events {
				written, err := stream.Chunks(event)
				if err != nil {
					t.Fatal(err)
				}
				chunks = append(chunks, written...)
				if err := built.Apply(event); err != nil {
					t.Fatal(err)
				}
			}
			if want, have := canonical(streamCase.Chunks), canonical(chunks); want != have {
				t.Errorf("the chunks are\n%s\nnot\n%s", have, want)
			}
			if want, have := canonical(streamCase.Message), canonical(built.Message); want != have {
				t.Errorf("the message is\n%s\nnot\n%s", have, want)
			}
		})
	}
}
