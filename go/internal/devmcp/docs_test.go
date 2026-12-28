package devmcp

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"os"
	"path/filepath"
	"testing"
	"testing/fstest"

	"halogenhq.dev/halogen/internal/development"
)

func TestTheNeutralCasesAnswerAsTheySay(t *testing.T) {
	data, err := os.ReadFile(filepath.Join("..", "..", "..", "conformance", "dev-mcp", "search.json"))
	if err != nil {
		t.Fatal(err)
	}
	var file struct {
		Files map[string]string `json:"files"`
		Cases []struct {
			Description string            `json:"description"`
			Tool        string            `json:"tool"`
			Arguments   map[string]string `json:"arguments"`
			Answer      jsontext.Value    `json:"answer"`
			Error       string            `json:"error"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(data, &file); err != nil {
		t.Fatal(err)
	}
	files := fstest.MapFS{}
	for name, markdown := range file.Files {
		files[name] = &fstest.MapFile{Data: []byte(markdown)}
	}
	docs, err := open(files)
	if err != nil {
		t.Fatal(err)
	}
	if len(file.Cases) == 0 {
		t.Fatal("search.json holds no case")
	}
	for _, test := range file.Cases {
		t.Run(test.Description, func(t *testing.T) {
			var answer jsontext.Value
			var err error
			switch test.Tool {
			case "search-docs":
				answer, err = encode(docs.search(test.Arguments["query"], test.Arguments["page"]))
			case "read-doc":
				answer, err = encode(docs.read(test.Arguments["page"], test.Arguments["heading"]))
			default:
				t.Fatalf("no case of %s reads the docs", test.Tool)
			}
			if refusal, ok := errors.AsType[development.Refusal](err); ok {
				if refusal.Error() != test.Error {
					t.Fatalf("it refuses with %q, not %q", refusal, test.Error)
				}
				return
			}
			if err != nil {
				t.Fatal(err)
			}
			want := test.Answer
			if err := errors.Join(answer.Canonicalize(), want.Canonicalize()); err != nil {
				t.Fatal(err)
			}
			if string(answer) != string(want) {
				t.Fatalf("it answers\n%s\nnot\n%s", answer, want)
			}
		})
	}
}
