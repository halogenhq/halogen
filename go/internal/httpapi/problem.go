// Package httpapi holds the problem documents of RFC 9457 that the panel's HTTP
// API fails with.
package httpapi

import (
	"encoding/json/jsontext"
	"net/http"
	"strings"
)

// ContentType is the media type of a problem document.
const ContentType = "application/problem+json"

// Problem is a problem document of RFC 9457, which the API answers every
// failure with.
type Problem struct {
	// Title is the status's reason phrase.
	Title  string `json:"title"`
	Status int    `json:"status"`
	// Detail says what went wrong and what to do, when the title doesn't.
	Detail string `json:"detail,omitzero"`
	// Errors are an invalid request's failures, each with the JSON Pointer
	// of the member that failed, when a member did.
	Errors []Error `json:"errors,omitzero"`
	// Record is the record as it is now, which a write over a version that
	// changed failed against.
	Record jsontext.Value `json:"record,omitzero"`
}

// Error is one failure of an invalid request.
type Error struct {
	Detail  string `json:"detail"`
	Pointer string `json:"pointer,omitzero"`
}

// New returns the problem of status, with detail unless it says no more than
// the title.
func New(status int, detail string) Problem {
	problem := Problem{Title: Title(status), Status: status}
	if detail != problem.Title {
		problem.Detail = detail
	}

	return problem
}

// Title returns the reason phrase of status, with RFC 9110's names.
func Title(status int) string {
	switch status {
	case http.StatusRequestEntityTooLarge:
		return "Payload Too Large"
	case http.StatusUnprocessableEntity:
		return "Unprocessable Entity"
	}
	if text := http.StatusText(status); text != "" {
		return text
	}

	return "Error"
}

// Pointer returns the JSON Pointer of the member at the dotted path key, such
// as /items/0/name for items.0.name, and nothing for the input as a whole.
func Pointer(key string) string {
	if key == "" {
		return ""
	}
	escape := strings.NewReplacer("~", "~0", "/", "~1")
	var pointer strings.Builder
	for segment := range strings.SplitSeq(key, ".") {
		pointer.WriteString("/" + escape.Replace(segment))
	}

	return pointer.String()
}
