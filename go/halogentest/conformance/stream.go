package conformance

import (
	"fmt"
	"strings"

	"halogenhq.dev/halogen/internal/contract"
)

// checkStream matches the chunks of a body of the AI SDK's UI message stream, each a MessageChunk of the contract.
func (e expected) checkStream(body string, captured map[string]any) []string {
	chunks, err := readStream(body)
	if err != nil {
		return []string{err.Error()}
	}
	var problems []string
	read := make([]any, len(chunks))
	for i, chunk := range chunks {
		if err := contract.Validate("assistant.schema.json#/$defs/MessageChunk", []byte(chunk)); err != nil {
			problems = append(problems, fmt.Sprintf("the stream's chunk %d isn't a MessageChunk: %v", i, err))
		}
		if read[i], err = contract.Decode([]byte(chunk)); err != nil {
			return append(problems, fmt.Sprintf("the stream's chunk %d isn't JSON: %s", i, chunk))
		}
	}
	want, _ := contract.Decode(e.Stream)
	checkDrawings(read, "stream", &problems)
	match(want, read, "stream", &problems)
	capture(want, read, captured)

	return problems
}

// readStream is the JSON of each data: event of a server-sent stream that ends with data: [DONE].
func readStream(body string) ([]string, error) {
	var chunks []string
	done := false
	for event := range strings.SplitSeq(body, "\n\n") {
		event = strings.TrimSpace(event)
		if event == "" {
			continue
		}
		data, ok := strings.CutPrefix(event, "data: ")
		switch {
		case !ok:
			return nil, fmt.Errorf("the stream has an event that is no data: line: %s", event)
		case done:
			return nil, fmt.Errorf("the stream goes on after [DONE]: %s", event)
		case data == "[DONE]":
			done = true
		default:
			chunks = append(chunks, data)
		}
	}
	if !done {
		return nil, fmt.Errorf("the stream doesn't end with data: [DONE]")
	}

	return chunks, nil
}
