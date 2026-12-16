package names

import (
	"crypto/sha256"
	"encoding/hex"
	"strings"
	"unicode/utf8"
)

const (
	storedLength = 255
	storedStart  = 190
)

// Stored returns name as a string column of the framework's tables holds
// it, in at most 255 characters: a longer one keeps its start, by which a
// run or a batch is recognized in its table, and ends in the hash of the
// whole.
func Stored(name string) string {
	if utf8.RuneCountInString(name) <= storedLength {
		return name
	}
	hash := sha256.Sum256([]byte(name))

	return string([]rune(name)[:storedStart]) + "." + hex.EncodeToString(hash[:])
}

// CacheKey returns the cache's key of name and parts, the host's values,
// which it hashes, since the cache puts its prefix before a key and :lock
// may follow it.
func CacheKey(name string, parts ...string) string {
	hash := sha256.Sum256([]byte(strings.Join(parts, "\x00")))

	return name + ":" + hex.EncodeToString(hash[:])
}
