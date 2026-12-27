package discussion

import (
	"encoding/json/v2"
	"os"
	"strings"
	"testing"
)

type sharedPrompt struct {
	Description string `json:"description"`
	Question    string `json:"question"`
	Reads       int    `json:"reads"`
	Repeats     map[string][2]any
	Messages    []struct {
		Author  *string `json:"author"`
		Answer  string  `json:"answer"`
		Deleted bool    `json:"deleted"`
		Text    string  `json:"text"`
	} `json:"messages"`
	Fields struct {
		Headline *string `json:"Headline"`
		Status   *string `json:"Status"`
	} `json:"fields"`
	Sends string `json:"sends"`
}

func TestThePromptIsTheSharedOne(t *testing.T) {
	data, err := os.ReadFile("../../../conformance/assistant/discussion.json")
	if err != nil {
		t.Fatal(err)
	}
	var shared struct {
		Now          string         `json:"now"`
		Asker        string         `json:"asker"`
		Host         string         `json:"host"`
		Instructions string         `json:"instructions"`
		Cases        []sharedPrompt `json:"cases"`
	}
	if err := json.Unmarshal(data, &shared, json.MatchCaseInsensitiveNames(true)); err != nil {
		t.Fatal(err)
	}
	if told := Instructions(shared.Host); told != shared.Instructions {
		t.Errorf("the instructions are\n%s\nand the shared ones\n%s", told, shared.Instructions)
	}
	for _, asked := range shared.Cases {
		t.Run(asked.Description, func(t *testing.T) {
			words := func(text string) string {
				for name, repeat := range asked.Repeats {
					text = strings.ReplaceAll(text, name, strings.Repeat(repeat[0].(string), int(repeat[1].(float64))))
				}

				return text
			}
			prompt := Prompt{Question: asked.Question, Asker: shared.Asker, Locale: "en", Today: shared.Now[:10]}
			for _, message := range asked.Messages {
				if message.Deleted || message.Answer != "" && message.Answer != "completed" {
					continue
				}
				said := Said{Author: message.Author, Text: words(message.Text)}
				if message.Answer != "" {
					said.Author = new("Assistant")
				}
				prompt.Messages = append([]Said{said}, prompt.Messages...)
			}
			for _, field := range []struct {
				label string
				value *string
			}{{"Headline", asked.Fields.Headline}, {"Status", asked.Fields.Status}} {
				read := Field{Label: field.label}
				if field.value != nil {
					read.Value = new(words(*field.value))
				}
				prompt.Fields = append(prompt.Fields, read)
			}
			text, err := prompt.Text()
			if err != nil {
				t.Fatal(err)
			}
			if want := words(asked.Sends); text != want {
				t.Errorf("the prompt is\n%s\nand the shared one\n%s", text, want)
			}
			if read := prompt.Read() + 1; read != asked.Reads {
				t.Errorf("the answer read %d messages, not %d", read, asked.Reads)
			}
		})
	}
}
