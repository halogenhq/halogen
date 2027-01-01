// Package etag writes the entity tag of a record's version, which the panel's
// pages and its HTTP API carry, and reads the If-Match and If-None-Match that
// compare it.
package etag

import (
	"encoding/base64"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// Of returns the strong entity tag of the record whose key is key at version:
// the URL-safe base64 of the JSON pair [key, version], quoted, so that a tag
// names its record and a tag of another record never matches.
func Of(key string, version schema.StoredVersion) (string, error) {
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
	version schema.StoredVersion
}

// ParseIfMatch reads an If-Match header. A weak tag, and one that Of
// didn't write, names nothing.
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
func (m IfMatch) VersionOf(key string, current schema.StoredVersion) (schema.StoredVersion, bool) {
	if m.Any {
		return current, true
	}
	for _, tag := range m.versions {
		if tag.key == key {
			return tag.version, true
		}
	}

	return schema.StoredVersion{}, false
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

func decode(opaque string) (string, schema.StoredVersion, bool) {
	pair, err := base64.RawURLEncoding.DecodeString(opaque)
	if err != nil {
		return "", schema.StoredVersion{}, false
	}
	var parts []jsontext.Value
	if json.Unmarshal(pair, &parts) != nil || len(parts) != 2 {
		return "", schema.StoredVersion{}, false
	}
	var key string
	var version schema.StoredVersion
	if json.Unmarshal(parts[0], &key) != nil || json.Unmarshal(parts[1], &version) != nil {
		return "", schema.StoredVersion{}, false
	}

	return key, version, true
}
