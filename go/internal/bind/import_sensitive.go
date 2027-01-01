package bind

import (
	"cmp"
	"slices"
	"strconv"
	"strings"
	"time"

	"halogenhq.dev/halogen/internal/codes"
	"halogenhq.dev/halogen/schema"
)

// Spellings returns what a message may quote of text, a cell of the column:
// the cell, its cast text and its items, each as it is, as field, the column's
// in the form, reads it, and as the amount, the day or the number that it is.
func (c ImportColumn) Spellings(text string, field schema.Component, zone *time.Location) []string {
	texts := []string{text}
	if c.Cast != nil {
		text = c.Cast(text)
		texts = append(texts, text)
	}
	if isList(heldType(c.Type)) {
		separator := ","
		if c.Separator != nil {
			separator = *c.Separator
		}
		texts = slices.AppendSeq(texts, strings.SplitSeq(text, separator))
	}
	var input struct {
		Currency   string `json:"currency"`
		MinorUnits bool   `json:"minorUnits"`
	}
	_ = readProps(field, &input)
	var spellings []string
	for _, text := range texts {
		text = strings.TrimSpace(text)
		read, err := CellText(field, text, zone)
		if err != nil {
			read = text
		}
		spellings = append(spellings, text, read)
		for _, moment := range []string{text, read} {
			if len(moment) >= len(time.DateOnly) && cellTime.MatchString(moment[:len(time.DateOnly)]) {
				spellings = append(spellings, moment[:len(time.DateOnly)])
			}
		}
		if amount, ok := codes.Amount(read, input.Currency); ok && input.MinorUnits {
			spellings = append(spellings, amount)
		}
		if number, err := strconv.ParseFloat(text, 64); err == nil {
			spellings = append(spellings, strconv.FormatFloat(number, 'f', -1, 64))
		}
	}

	return spellings
}

// Conceal returns reason, why a row failed, with a mark in place of each of
// texts, what the cells of its sensitive columns hold. Any message may quote
// one, a host's own included.
func Conceal(reason string, texts []string) string {
	// A text may hold a shorter one.
	slices.SortFunc(texts, func(a, b string) int { return cmp.Compare(len(b), len(a)) })
	for _, text := range texts {
		if text != "" {
			reason = without(reason, text)
		}
	}

	return reason
}

// The 1 of 10 is no quote of a cell that holds 1.
func without(reason, text string) string {
	isWord := func(at int) bool {
		if at < 0 || at >= len(reason) {
			return false
		}
		char := reason[at]

		return '0' <= char && char <= '9' || 'a' <= char && char <= 'z' || 'A' <= char && char <= 'Z'
	}
	var concealed strings.Builder
	kept := 0
	for from := 0; ; {
		start := strings.Index(reason[from:], text)
		if start < 0 {
			break
		}
		start += from
		from = start + len(text)
		if !isWord(start-1) && !isWord(from) {
			concealed.WriteString(reason[kept:start] + "•••")
			kept = from
		}
	}

	return concealed.String() + reason[kept:]
}
