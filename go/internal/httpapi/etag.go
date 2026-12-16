// Package httpapi holds what the panel's HTTP API answers with that needs no
// panel: its records' entity tags, the If-Match and If-None-Match headers that
// compare them, and the problem documents of RFC 9457 that it fails with.
package httpapi

import (
	"encoding/base64"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// ETag returns the strong entity tag of the record whose key is key at
// version: the URL-safe base64 of the JSON pair [key, version], quoted, so
// that a tag names its record and a tag of another record never matches.
func ETag(key string, version schema.RecordVersion) (string, error) {
	pair, err := json.Marshal([]any{key, version})
	if err != nil {
		return "", err
	}

	return `"` + base64.RawURLEncoding.EncodeToString(pair) + `"`, nil
}

// IfMatch is what an If-Match header asks: any current version for *, or
// else the versions of the records that its strong tags name.
type IfMatch struct {
	Any      bool
	versions []tagged
}

type tagged struct {
	key     string
	version schema.RecordVersion
}

// ParseIfMatch reads an If-Match header. A weak tag, and one that no ETag
// wrote, names nothing.
func ParseIfMatch(header string) IfMatch {
	if strings.TrimSpace(header) == "*" {
		return IfMatch{Any: true}
	}
	var asked IfMatch
	for _, tag := range tags(header) {
		if tag.weak {
			continue
		}
		if key, version, ok := decode(tag.opaque); ok {
			asked.versions = append(asked.versions, tagged{key, version})
		}
	}

	return asked
}

// VersionOf returns the version that the header names for the record whose
// key is key, and current for *.
func (m IfMatch) VersionOf(key string, current schema.RecordVersion) (schema.RecordVersion, bool) {
	if m.Any {
		return current, true
	}
	for _, tag := range m.versions {
		if tag.key == key {
			return tag.version, true
		}
	}

	return schema.RecordVersion{}, false
}

// NoneMatchFails reports whether an If-None-Match header matches etag, which
// it compares weakly, as RFC 9110 has it: the record is the one that the
// client holds.
func NoneMatchFails(header, etag string) bool {
	if strings.TrimSpace(header) == "*" {
		return true
	}
	opaque := strings.Trim(etag, `"`)
	for _, tag := range tags(header) {
		if tag.opaque == opaque {
			return true
		}
	}

	return false
}

type tag struct {
	weak   bool
	opaque string
}

func tags(header string) []tag {
	var found []tag
	rest := header
	for {
		rest = strings.TrimLeft(rest, ", \t")
		if rest == "" {
			return found
		}
		quoted, weak := strings.CutPrefix(rest, "W/")
		open, ok := strings.CutPrefix(quoted, `"`)
		if !ok {
			_, after, found := strings.Cut(rest, ",")
			if !found {
				after = ""
			}
			rest = after
			continue
		}
		opaque, after, closed := strings.Cut(open, `"`)
		if !closed {
			return found
		}
		found = append(found, tag{weak: weak, opaque: opaque})
		rest = after
	}
}

func decode(opaque string) (string, schema.RecordVersion, bool) {
	pair, err := base64.RawURLEncoding.DecodeString(opaque)
	if err != nil {
		return "", schema.RecordVersion{}, false
	}
	var parts []jsontext.Value
	if json.Unmarshal(pair, &parts) != nil || len(parts) != 2 {
		return "", schema.RecordVersion{}, false
	}
	var key string
	var version schema.RecordVersion
	if json.Unmarshal(parts[0], &key) != nil || json.Unmarshal(parts[1], &version) != nil {
		return "", schema.RecordVersion{}, false
	}

	return key, version, true
}
