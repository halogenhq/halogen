// Package redaction takes out of a schema what differs from run to run or
// tells a secret, which neither a snapshot nor halogen:mcp shows.
package redaction

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"io"
	"slices"
	"strings"
	"time"
)

const redacted = "[redacted]"

// Defaults replaces the default of each field of form that columns names,
// which its DefaultFunc gives the request.
func Defaults(value jsontext.Value, columns []string) (jsontext.Value, error) {
	switch value.Kind() {
	case '{':
		var object map[string]jsontext.Value
		if err := json.Unmarshal(value, &object); err != nil {
			return nil, err
		}
		var name string
		if raw, ok := object["name"]; ok && raw.Kind() == '"' {
			if err := json.Unmarshal(raw, &name); err != nil {
				return nil, err
			}
		}
		for key, member := range object {
			if key == "default" && slices.Contains(columns, name) {
				object[key] = jsontext.Value(`"[DefaultFunc]"`)
				continue
			}
			redacted, err := Defaults(member, columns)
			if err != nil {
				return nil, err
			}
			object[key] = redacted
		}
		return json.Marshal(object, json.Deterministic(true))
	case '[':
		var items []jsontext.Value
		if err := json.Unmarshal(value, &items); err != nil {
			return nil, err
		}
		for i, item := range items {
			redacted, err := Defaults(item, columns)
			if err != nil {
				return nil, err
			}
			items[i] = redacted
		}
		return json.Marshal(items)
	}

	return value, nil
}

// Redact returns value, written with options, without what an application
// keeps to itself: a secret's value, by its key, a URL's signature, a date
// and time, and the application's URL, appURL. Its members are sorted, since
// a component's props come from a map.
func Redact(value jsontext.Value, appURL string, options ...jsontext.Options) ([]byte, error) {
	appURL = strings.TrimSuffix(appURL, "/")
	value = slices.Clone(value)
	if err := value.Canonicalize(); err != nil {
		return nil, err
	}
	decoder := jsontext.NewDecoder(bytes.NewReader(value))
	var out bytes.Buffer
	encoder := jsontext.NewEncoder(&out, options...)
	for {
		token, err := decoder.ReadToken()
		if errors.Is(err, io.EOF) {
			break
		}
		if err != nil {
			return nil, err
		}
		if token.Kind() != '"' {
			if err := encoder.WriteToken(token); err != nil {
				return nil, err
			}
			continue
		}
		text := token.String()
		if kind, length := decoder.StackIndex(decoder.StackDepth()); kind == '{' && length%2 == 1 {
			if err := encoder.WriteToken(token); err != nil {
				return nil, err
			}
			if isSecret(text) {
				if err := decoder.SkipValue(); err != nil {
					return nil, err
				}
				if err := encoder.WriteToken(jsontext.String(redacted)); err != nil {
					return nil, err
				}
			}
			continue
		}
		if err := encoder.WriteToken(jsontext.String(redactText(text, appURL))); err != nil {
			return nil, err
		}
	}

	return out.Bytes(), nil
}

func redactText(text, appURL string) string {
	if isTimestamp(text) {
		return "[timestamp]"
	}
	if appURL != "" && strings.HasPrefix(text, appURL) {
		text = "{APP_URL}" + text[len(appURL):]
	}
	url, query, ok := strings.Cut(text, "?")
	if !ok {
		return text
	}
	pairs := strings.Split(query, "&")
	for i, pair := range pairs {
		if name, _, _ := strings.Cut(pair, "="); name == "signature" {
			pairs[i] = "signature=" + redacted
		}
	}

	return url + "?" + strings.Join(pairs, "&")
}

func isSecret(key string) bool {
	key = strings.ToLower(strings.NewReplacer("_", "", "-", "").Replace(key))
	for _, name := range []string{"token", "csrf", "xsrf", "password", "secret", "apikey"} {
		if strings.HasSuffix(key, name) {
			return true
		}
	}

	return false
}

// A date alone holds from run to run.
var timestampLayouts = []string{time.RFC3339Nano, "2006-01-02T15:04:05.999999999", "2006-01-02 15:04:05.999999999", "2006-01-02T15:04", "2006-01-02 15:04"}

func isTimestamp(text string) bool {
	for _, layout := range timestampLayouts {
		if _, err := time.Parse(layout, text); err == nil {
			return true
		}
	}

	return false
}
