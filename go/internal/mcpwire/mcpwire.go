// Package mcpwire is what passes between a panel and the transport of its MCP
// server. It names no type of the SDK that the transport speaks the protocol
// with, so a host without an MCP server links none of it.
package mcpwire

import (
	"encoding/json/jsontext"
	"fmt"
	"time"
)

// Server answers one request of a client as the user that its credential
// names.
type Server interface {
	// Info says what the server is.
	Info() Info
	// ShowsScreens is whether the panel has a document that a client draws its
	// screens with.
	ShowsScreens() bool
	// Tools are the tools that the client reaches, in their order. One that
	// draws has the tool that shows a screen.
	Tools(draws bool) ([]Tool, error)
	// Document is the document at uri, or today's for "". It is nil for an
	// address that isn't a document's.
	Document(uri string) (*Document, error)
	// Call runs a tool. An error is the protocol's, an [*Error].
	Call(call Call) (Result, error)
	// Task answers the state of a task, and CancelTask cancels one.
	Task(id string) (Task, error)
	CancelTask(id string) error
}

// Info is what the server tells a client of itself.
type Info struct {
	Name, Title, Version, Website, Instructions string
	// Icon is the URL of the server's icon, or "".
	Icon string
}

// Tool is a tool as the server lists it, with the JSON Schemas of what it
// takes and answers.
type Tool struct {
	Name, Title, Description string
	Input, Output            map[string]any
	// ReadOnly, Destructive and Idempotent are hints, by which no client is
	// authorized.
	ReadOnly, Destructive, Idempotent bool
	// Document is the address of the document that draws what the tool
	// answers, or "".
	Document string
}

// Document is an HTML document that a client draws in its chat.
type Document struct {
	URI, Name, Title, Description, HTML string
}

// Elicitation is how a client asks its user something for the server.
type Elicitation int

// The ways a client asks.
const (
	ElicitsNothing Elicitation = iota
	ElicitsForms
	// ElicitsURLs opens a page for the user, and takes no form.
	ElicitsURLs
)

// Call is a client's call of a tool.
type Call struct {
	Tool string
	// Arguments is the JSON that the client sent, nil for none.
	Arguments jsontext.Value
	// Answers are the user's answers to what an earlier call asked, by the
	// ID of the question, and State what that call gave the client to send
	// back.
	Answers map[string]Answer
	State   string
	// TakesQuestions is whether the request's protocol lets a result ask the
	// user something, and Elicitation how the client asks it.
	TakesQuestions bool
	Elicitation    Elicitation
	// TakesTasks is whether the client follows a task.
	TakesTasks bool
	// Draws is whether the client draws a document of the server's.
	Draws bool
}

// Answer is what the user answered a question.
type Answer struct {
	Accepted bool
	Content  map[string]any
}

// Result is what a tool answers: its text and the JSON beside it, or a
// question for the user, or the task that goes on with the call.
type Result struct {
	Text       string
	Structured jsontext.Value
	IsError    bool
	// Meta is what the client reads and gives no model.
	Meta     map[string]any
	Question *Question
	Task     *Task
}

// Question asks the user something before the tool runs: a form of Schema, or
// the page at URL. The client calls the tool again with the answer and State.
type Question struct {
	ID, Message string
	Schema      map[string]any
	URL         string
	State       string
}

// TaskStatus is where a task is.
type TaskStatus string

// The statuses of a task.
const (
	TaskWorking   TaskStatus = "working"
	TaskCompleted TaskStatus = "completed"
	TaskCancelled TaskStatus = "cancelled"
)

// Task is work that goes on after its call answered.
type Task struct {
	ID     string
	Status TaskStatus
	// Message tells the user how far a working task is.
	Message            string
	Created, Updated   time.Time
	Lifetime, Interval time.Duration
	// Result is a completed task's.
	Result *Result
}

// The codes of JSON-RPC that a server answers with.
const (
	InvalidParams = -32602
	Internal      = -32603
)

// Error is an error of the protocol rather than a tool's, with a message that
// is safe to show.
type Error struct {
	Code    int64
	Message string
}

func (e *Error) Error() string {
	return fmt.Sprintf("%s (%d)", e.Message, e.Code)
}
