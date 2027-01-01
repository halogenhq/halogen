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
	"os/exec"
	"path/filepath"
	"slices"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/lang"

	"halogenhq.dev/halogen/i18n"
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
// or with the community's, as lang:publish adds Laravel's. It keeps the
// translations that are there.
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
	tag, err := localize.Tag(locale)
	if err != nil {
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
	given, err := readCommunity(ctx, tag)
	if err != nil {
		c.Warnf("The community's translations can't be read: %v.", err)
	}
	filled := fill(ctx, lines, given.translations, translator.English())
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
	switch added := len(lines) - before; {
	case added == 0 && filled > 0:
	case added == 0:
		c.Info("No messages to add to " + display + ".")
	case added == 1:
		c.Success("1 message added to " + display + ".")
	default:
		c.Successf("%d messages added to %s.", added, display)
	}
	if filled > 0 {
		reviewed := "Nobody who reads the language has reviewed them."
		if len(given.reviewers) > 0 {
			reviewed = "Reviewed by " + strings.Join(given.reviewers, ", ") + "."
		}
		c.Infof("Translated by the community: %d. %s", filled, reviewed)
	}

	return nil
}

// The language's file in the application's lang directory, and whether the directory has a Go file to embed it.
func languageFile(directory, locale string) (name string, isEmbedded bool, err error) {
	entries, err := os.ReadDir(directory)
	if err != nil && !errors.Is(err, fs.ErrNotExist) {
		return "", false, err
	}
	isEmbedded = slices.ContainsFunc(entries, func(entry fs.DirEntry) bool {
		return strings.HasSuffix(entry.Name(), ".go") && !strings.HasSuffix(entry.Name(), "_test.go")
	})

	return cmp.Or(fileOf(entries, locale), locale+".json"), isEmbedded, nil
}

// The language's file as the directory spells it, such as pt_BR.json for pt-br, or "" for none.
func fileOf(entries []fs.DirEntry, locale string) string {
	for _, entry := range entries {
		if name, ok := strings.CutSuffix(entry.Name(), ".json"); ok && strings.EqualFold(strings.ReplaceAll(name, "_", "-"), strings.ReplaceAll(locale, "_", "-")) {
			return entry.Name()
		}
	}

	return ""
}

// The community's translations into a language, and who has reviewed them.
type community struct {
	translations map[string]jsontext.Value
	reviewers    []string
}

// The ones into the language of tag, or else into the language without its region. No binary embeds them: they are read
// from the module's source, where the go command finds it.
func readCommunity(ctx context.Context, tag string) (community, error) {
	module, err := exec.CommandContext(ctx, "go", "list", "-mod=readonly", "-m", "-f", "{{.Dir}}", "halogenhq.dev/halogen").Output()
	if err != nil {
		return community{}, fmt.Errorf("go list: %w", err)
	}
	source := strings.TrimSpace(string(module))
	if source == "" {
		return community{}, errors.New("run `go mod download halogenhq.dev/halogen` first")
	}
	directory := filepath.Join(source, "internal", "lang", "community")
	entries, err := os.ReadDir(directory)
	if err != nil {
		return community{}, err
	}
	language, _, _ := strings.Cut(tag, "-")
	name := cmp.Or(fileOf(entries, tag), fileOf(entries, language))
	if name == "" {
		return community{}, nil
	}
	var found community
	if err := readJSON(filepath.Join(directory, name), &found.translations); err != nil {
		return community{}, err
	}
	var reviewers map[string][]string
	if err := readJSON(filepath.Join(directory, "reviewers.json"), &reviewers); err != nil {
		return community{}, err
	}
	found.reviewers = reviewers[strings.TrimSuffix(name, ".json")]

	return found, nil
}

func readJSON(path string, into any) error {
	data, err := os.ReadFile(path)
	if err != nil {
		return err
	}

	return json.Unmarshal(data, into)
}

// Gives each text of the application that has no translation the community's, and returns how many it gave.
func fill(ctx context.Context, lines, translations map[string]jsontext.Value, english map[string]bool) int {
	// A plugin's file in Vietnamese has each of its texts, so one that none has is of a plugin that isn't there. One that
	// nothing translates reads as its singular.
	vietnamese := lang.WithLocale(ctx, i18n.Vietnamese)
	filled := 0
	for text, translation := range translations {
		if _, ok := english[text]; !ok && localize.TranslateCount(vietnamese, 1, "", text) == "" {
			continue
		}
		if line, ok := lines[text]; !ok || isEmpty(line) {
			lines[text] = translation
			filled++
		}
	}

	return filled
}

func isEmpty(line jsontext.Value) bool {
	if line.Kind() != '{' {
		return string(line) == `""`
	}
	var forms map[string]string
	if err := json.Unmarshal(line, &forms); err != nil {
		return false
	}

	return !slices.ContainsFunc(slices.Collect(maps.Values(forms)), func(form string) bool { return form != "" })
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
