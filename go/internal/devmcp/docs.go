package devmcp

import (
	"cmp"
	"errors"
	"fmt"
	"io/fs"
	"math/bits"
	"slices"
	"strings"
	"sync"
	"unicode"

	"halogenhq.dev/halogen/internal/development"
)

const (
	maxMatches       = 10
	maxMatchesOfPage = 3
	excerptLength    = 300
	excerptLead      = 60
)

// Searched and read as conformance/dev-mcp/search.json says.
type library struct {
	Pages []page `json:"pages"`

	index func() []entry
}

type page struct {
	Page     string    `json:"page"`
	Title    string    `json:"title"`
	Sections []section `json:"sections"`
}

type section struct {
	Depth    int    `json:"depth"`
	Heading  string `json:"heading"`
	Markdown string `json:"markdown"`
}

type entry struct {
	page, section     int
	ofPage, ofHeading map[string]bool
	ofText            map[string]int
}

type matches struct {
	Matches []pageMatch `json:"matches"`
}

type pageMatch struct {
	Page    string `json:"page"`
	Title   string `json:"title"`
	Heading string `json:"heading"`
	Excerpt string `json:"excerpt"`
}

type document struct {
	Page     string `json:"page"`
	Title    string `json:"title"`
	Markdown string `json:"markdown"`
}

var docs = sync.OnceValues(func() (*library, error) {
	docs := &library{}
	err := decode("docs.json", docs)
	if errors.Is(err, fs.ErrNotExist) {
		return nil, development.Refusal("This build of Halogen holds no docs. Read them at https://halogenhq.dev.")
	}
	docs.indexed()

	return docs, err
})

func (l *library) indexed() {
	l.index = sync.OnceValue(l.entries)
}

func (l *library) entries() []entry {
	var entries []entry
	for at, page := range l.Pages {
		ofPage := wordSet(page.Page, page.Title)
		for i, section := range page.Sections {
			ofText := map[string]int{}
			for _, word := range words([]rune(section.Markdown)) {
				ofText[word.text]++
			}
			entries = append(entries, entry{page: at, section: i, ofPage: ofPage, ofHeading: wordSet(section.Heading), ofText: ofText})
		}
	}

	return entries
}

func (e entry) place(word string) int {
	place := min(e.ofText[word], 3)
	if e.ofPage[word] {
		place += 6
	}
	if e.ofHeading[word] {
		place += 4
	}

	return place
}

func (l *library) search(query, under string) (matches, error) {
	var sought []string
	for _, word := range words([]rune(query)) {
		if !slices.Contains(sought, word.text) {
			sought = append(sought, word.text)
		}
	}
	if len(sought) == 0 {
		return matches{}, development.Refusal("`query` holds no word to look for.")
	}
	entries := l.index()
	rarity := make([]int, len(sought))
	for i, word := range sought {
		holding := 0
		for _, entry := range entries {
			if entry.place(word) > 0 {
				holding++
			}
		}
		if holding > 0 {
			rarity[i] = bits.Len(uint(len(entries) / holding))
		}
	}
	type scored struct {
		entry
		score int
	}
	var found []scored
	for _, entry := range entries {
		if under != "" && !isUnder(l.Pages[entry.page].Page, under) {
			continue
		}
		held, score := 0, 0
		for i, word := range sought {
			if place := entry.place(word); place > 0 {
				held++
				score += place * rarity[i]
			}
		}
		if held > 0 {
			found = append(found, scored{entry, held * score})
		}
	}
	slices.SortStableFunc(found, func(a, b scored) int { return cmp.Compare(b.score, a.score) })
	answer := matches{Matches: []pageMatch{}}
	ofPage := map[int]int{}
	for _, entry := range found {
		ofPage[entry.page]++
		if ofPage[entry.page] > maxMatchesOfPage {
			continue
		}
		page := l.Pages[entry.page]
		section := page.Sections[entry.section]
		answer.Matches = append(answer.Matches, pageMatch{page.Page, page.Title, section.Heading, excerpt(section.Markdown, sought)})
		if len(answer.Matches) == maxMatches {
			break
		}
	}

	return answer, nil
}

func (l *library) read(path, heading string) (document, error) {
	at := slices.IndexFunc(l.Pages, func(page page) bool { return page.Page == path })
	if at < 0 {
		return document{}, development.Refusal(fmt.Sprintf("The docs have no page `%s`. Find one with `search-docs`.", path))
	}
	page := l.Pages[at]
	sections := page.Sections
	if heading != "" {
		start := slices.IndexFunc(sections, func(section section) bool { return strings.EqualFold(section.Heading, heading) })
		if start < 0 {
			var headings []string
			for _, section := range sections {
				headings = append(headings, section.Heading)
			}
			return document{}, development.Refusal(fmt.Sprintf("`%s` has no section `%s`. Its sections: %s.", path, heading, strings.Join(headings, "; ")))
		}
		end := start + 1
		for end < len(sections) && sections[end].Depth > sections[start].Depth {
			end++
		}
		sections = sections[start:end]
	}
	var blocks []string
	for _, section := range sections {
		blocks = append(blocks, strings.Repeat("#", section.Depth)+" "+section.Heading)
		if section.Markdown != "" {
			blocks = append(blocks, section.Markdown)
		}
	}

	return document{page.Page, page.Title, strings.Join(blocks, "\n\n")}, nil
}

func isUnder(page, path string) bool {
	rest, ok := strings.CutPrefix(page, path)

	return ok && (rest == "" || strings.HasPrefix(rest, "/"))
}

// A word with the index of the character that it starts at.
type placedWord struct {
	at   int
	text string
}

func words(text []rune) []placedWord {
	var found []placedWord
	for at := 0; at < len(text); {
		if !isASCIIAlphanumeric(text[at]) {
			at++
			continue
		}
		end := at + 1
		for end < len(text) && isASCIIAlphanumeric(text[end]) && (!unicode.IsUpper(text[end]) || unicode.IsUpper(text[end-1])) {
			end++
		}
		word := strings.ToLower(string(text[at:end]))
		if len(word) > 3 && strings.HasSuffix(word, "s") && !strings.HasSuffix(word, "ss") {
			word = word[:len(word)-1]
		}
		found = append(found, placedWord{at, word})
		at = end
	}

	return found
}

func isASCIIAlphanumeric(r rune) bool {
	return r >= '0' && r <= '9' || r >= 'a' && r <= 'z' || r >= 'A' && r <= 'Z'
}

func wordSet(texts ...string) map[string]bool {
	set := map[string]bool{}
	for _, text := range texts {
		for _, word := range words([]rune(text)) {
			set[word.text] = true
		}
	}

	return set
}

func excerpt(markdown string, sought []string) string {
	text := []rune(strings.Join(strings.Fields(markdown), " "))
	if len(text) <= excerptLength {
		return string(text)
	}
	first := 0
	for _, word := range words(text) {
		if slices.Contains(sought, word.text) {
			first = word.at
			break
		}
	}
	start := max(first-excerptLead, 0)
	for start > 0 && start < len(text) && text[start-1] != ' ' {
		start++
	}
	if start >= len(text) {
		start = 0
	}
	end := start + excerptLength
	if end >= len(text) {
		end = len(text)
	} else {
		for cut := end; cut >= start; cut-- {
			if text[cut] == ' ' {
				end = cut
				break
			}
		}
	}
	shown := string(text[start:end])
	if start > 0 {
		shown = "…" + shown
	}
	if end < len(text) {
		shown += "…"
	}

	return shown
}
