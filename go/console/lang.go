package console

import (
	"bytes"
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io/fs"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"

	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
)

// As lang:publish writes it.
const langFile = `package lang

import "embed"

//go:embed *.json
var Files embed.FS
`

// langCommand is halogen:lang, which adds Halogen's messages to a language's
// file in the application's lang directory, each with an empty translation,
// as lang:publish adds Laravel's. It keeps the translations that are there.
type langCommand struct{}

// Name returns the command's name.
func (*langCommand) Name() string { return "halogen:lang" }

// Description returns the command's summary.
func (*langCommand) Description() string { return "Add Halogen's messages to a language file" }

// Arguments declares LOCALE, the language to translate into.
func (*langCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "LOCALE", Description: "The language to translate into, such as es or pt_BR", Required: true}}
}

// Run writes the language's file.
func (*langCommand) Run(ctx context.Context, c *console.Console) error {
	locale := c.Args[0]
	tag := strings.ReplaceAll(locale, "_", "-")
	if err := localize.CheckTag(tag); err != nil {
		return console.Usagef("%v", err)
	}
	translator, err := messages.New()
	if err != nil {
		return err
	}
	if _, ok := translator.Negotiate(tag); ok {
		c.Info("Halogen has its own messages for `" + locale + "`.")
		return nil
	}
	directory := filepath.Join(config.From(ctx).App.BasePath, "lang")
	name, isEmbedded, err := languageFile(directory, locale)
	if err != nil {
		return err
	}
	path, display := filepath.Join(directory, name), "`lang/"+name+"`"
	lines := map[string]jsontext.Value{}
	if data, err := os.ReadFile(path); err == nil {
		if err := json.Unmarshal(data, &lines); err != nil {
			return fmt.Errorf("%s isn't valid: %w", display, err)
		}
	} else if !errors.Is(err, fs.ErrNotExist) {
		return err
	}
	before := len(lines)
	if err := addMessages(lines, translator.English(), localize.PluralCategories(tag)); err != nil {
		return err
	}
	data, err := encodeLanguage(lines)
	if err != nil {
		return fmt.Errorf("%s isn't valid: %w", display, err)
	}
	if err := os.MkdirAll(directory, 0o755); err != nil {
		return err
	}
	if err := os.WriteFile(path, data, 0o644); err != nil {
		return err
	}
	if !isEmbedded {
		if err := create(filepath.Join(directory, "lang.go"), []byte(langFile)); err != nil {
			return err
		}
		c.Info("Register your translations with `Translations: lang.Files` in `bootstrap/app.go`.")
	}
	switch added := len(lines) - before; added {
	case 0:
		c.Info("No messages to add to " + display + ".")
	case 1:
		c.Success("1 message added to " + display + ".")
	default:
		c.Successf("%d messages added to %s.", added, display)
	}

	return nil
}

// The language's file as the directory spells it, such as pt_BR.json for pt-br, and whether the directory has a Go
// file to embed it.
func languageFile(directory, locale string) (name string, isEmbedded bool, err error) {
	entries, err := os.ReadDir(directory)
	if err != nil && !errors.Is(err, fs.ErrNotExist) {
		return "", false, err
	}
	name = locale + ".json"
	for _, entry := range entries {
		if existing, ok := strings.CutSuffix(entry.Name(), ".json"); ok && strings.EqualFold(strings.ReplaceAll(existing, "_", "-"), strings.ReplaceAll(locale, "_", "-")) {
			name = entry.Name()
		}
		if strings.HasSuffix(entry.Name(), ".go") && !strings.HasSuffix(entry.Name(), "_test.go") {
			isEmbedded = true
		}
	}

	return name, isEmbedded, nil
}

func addMessages(lines map[string]jsontext.Value, english map[string]bool, categories []string) error {
	empty := make(map[string]string, len(categories))
	for _, category := range categories {
		empty[category] = ""
	}
	forms, err := json.Marshal(empty)
	if err != nil {
		return err
	}
	for text, isCounted := range english {
		if _, ok := lines[text]; ok {
			continue
		}
		lines[text] = jsontext.Value(`""`)
		if isCounted {
			lines[text] = forms
		}
	}

	return nil
}

// In the order that lang:publish writes, so that running the two in turn leaves the file alone.
func encodeLanguage(lines map[string]jsontext.Value) ([]byte, error) {
	var out bytes.Buffer
	encoder := jsontext.NewEncoder(&out, jsontext.WithIndent("    "))
	texts := slices.SortedFunc(maps.Keys(lines), func(a, b string) int {
		return cmp.Or(strings.Compare(strings.ToLower(a), strings.ToLower(b)), strings.Compare(a, b))
	})
	if err := encoder.WriteToken(jsontext.BeginObject); err != nil {
		return nil, err
	}
	for _, text := range texts {
		if err := encoder.WriteToken(jsontext.String(text)); err != nil {
			return nil, err
		}
		value := lines[text]
		if value.Kind() == '{' {
			var forms map[string]jsontext.Value
			if err := json.Unmarshal(value, &forms); err != nil {
				return nil, err
			}
			if err := writeForms(encoder, forms); err != nil {
				return nil, err
			}
			continue
		}
		if err := encoder.WriteValue(value); err != nil {
			return nil, err
		}
	}
	if err := encoder.WriteToken(jsontext.EndObject); err != nil {
		return nil, err
	}

	return append(bytes.TrimSpace(out.Bytes()), '\n'), nil
}

func writeForms(encoder *jsontext.Encoder, forms map[string]jsontext.Value) error {
	if err := encoder.WriteToken(jsontext.BeginObject); err != nil {
		return err
	}
	// An exact number such as =0 is no category, so it comes first.
	order := func(form string) int { return slices.Index(localize.PluralCategoryNames, form) }
	for _, form := range slices.SortedFunc(maps.Keys(forms), func(a, b string) int { return cmp.Or(cmp.Compare(order(a), order(b)), strings.Compare(a, b)) }) {
		if err := encoder.WriteToken(jsontext.String(form)); err != nil {
			return err
		}
		if err := encoder.WriteValue(forms[form]); err != nil {
			return err
		}
	}

	return encoder.WriteToken(jsontext.EndObject)
}
