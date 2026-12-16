package stdio_test

import (
	"bufio"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"io"
	"testing"

	"github.com/modelcontextprotocol/go-sdk/mcp"
	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	_ "halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/devmcp"
	"halogenhq.dev/halogen/internal/devmcp/stdio"
	"halogenhq.dev/halogen/internal/registry"
)

type request struct {
	method, params string
}

type message struct {
	Result struct {
		Instructions string `json:"instructions"`
		Tools        []struct {
			Name        string `json:"name"`
			Annotations struct {
				ReadOnly  bool  `json:"readOnlyHint"`
				OpenWorld *bool `json:"openWorldHint"`
			} `json:"annotations"`
		} `json:"tools"`
		StructuredContent jsontext.Value `json:"structuredContent"`
		Content           []struct {
			Text string `json:"text"`
		} `json:"content"`
		IsError bool `json:"isError"`
	} `json:"result"`
	Error *struct {
		Code int `json:"code"`
	} `json:"error"`
}

// A line each way, as a client of the 2026-07-28 revision sends them on a pipe.
func answers(t *testing.T, ctx context.Context, requests ...request) []message {
	t.Helper()
	in, write := io.Pipe()
	read, out := io.Pipe()
	served := make(chan error, 1)
	go func() {
		served <- stdio.Serve(ctx, &mcp.IOTransport{Reader: in, Writer: out})
		_ = out.Close()
	}()
	lines := bufio.NewReader(read)
	answers := make([]message, len(requests))
	for id, request := range requests {
		params := jsontext.Value(request.params)
		sent := map[string]jsontext.Value{}
		if err := json.Unmarshal(params, &sent); err != nil {
			t.Fatal(err)
		}
		sent["_meta"] = jsontext.Value(`{
			"io.modelcontextprotocol/protocolVersion": "2026-07-28",
			"io.modelcontextprotocol/clientInfo": {"name": "test", "version": "1"},
			"io.modelcontextprotocol/clientCapabilities": {}
		}`)
		line, err := json.Marshal(map[string]any{"jsonrpc": "2.0", "id": id, "method": request.method, "params": sent})
		if err != nil {
			t.Fatal(err)
		}
		if _, err := fmt.Fprintf(write, "%s\n", line); err != nil {
			t.Fatal(err)
		}
		answer, err := lines.ReadBytes('\n')
		if err != nil {
			t.Fatalf("%s has no answer: %v", request.method, err)
		}
		if err := json.Unmarshal(answer, &answers[id], json.RejectUnknownMembers(false)); err != nil {
			t.Fatalf("%s isn't one message: %v", answer, err)
		}
	}
	if err := write.Close(); err != nil {
		t.Fatal(err)
	}
	if err := <-served; err != nil {
		t.Errorf("the server ends with %v once its client closes the input", err)
	}

	return answers
}

// What the package of the command that serves registers.
func withoutPanels(app *laravel.Registrar) error {
	registry.For(app)

	return nil
}

func TestAClientDiscoversTheServerListsItsToolsAndCallsOne(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Register: withoutPanels})
	got := answers(t, client.Context(),
		request{"server/discover", `{}`},
		request{"tools/list", `{}`},
		request{"tools/call", `{"name": "list-resources", "arguments": {}}`},
		request{"tools/call", `{"name": "read-doc", "arguments": {"pages": "forms"}}`},
		request{"tools/call", `{"name": "drop-table"}`},
	)
	definition := devmcp.Define()
	if got[0].Result.Instructions != definition.Instructions {
		t.Errorf("the instructions are %q", got[0].Result.Instructions)
	}
	listed := got[1].Result.Tools
	if len(listed) != len(definition.Tools) {
		t.Fatalf("the server lists %+v", listed)
	}
	for _, tool := range listed {
		if _, ok := devmcp.Find(tool.Name); !ok || !tool.Annotations.ReadOnly || tool.Annotations.OpenWorld == nil || *tool.Annotations.OpenWorld {
			t.Errorf("a tool is listed as %+v", tool)
		}
	}
	const none = `{"panels":[]}`
	if answer := got[2].Result; string(answer.StructuredContent) != none || len(answer.Content) != 1 || answer.Content[0].Text != none || answer.IsError {
		t.Errorf("an application with no panel answers %+v", answer)
	}
	if refusal := got[3].Result; !refusal.IsError || refusal.Content[0].Text != "Unknown argument `pages`." {
		t.Errorf("an unknown argument answers %+v", refusal)
	}
	if got[4].Error == nil || got[4].Error.Code != -32602 {
		t.Errorf("an unknown tool answers %+v", got[4])
	}
}

func TestProductionListsNoToolAndSaysWhy(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Register: withoutPanels}, laraveltest.Env(map[string]string{"APP_ENV": "production"}))
	got := answers(t, client.Context(),
		request{"server/discover", `{}`},
		request{"tools/list", `{}`},
		request{"tools/call", `{"name": "list-resources", "arguments": {}}`},
	)
	closed := devmcp.Define().Closed
	if got[0].Result.Instructions != closed || len(got[1].Result.Tools) != 0 {
		t.Errorf("production is discovered as %+v and lists %+v", got[0].Result, got[1].Result.Tools)
	}
	if refusal := got[2].Result; !refusal.IsError || refusal.Content[0].Text != closed {
		t.Errorf("production answers %+v", refusal)
	}
}
