package devmcp

import (
	"cmp"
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
	pages   []page
	entries []entry
}

type page struct {
	path, title string
	sections    []section
}

type section struct {
	depth             int
	heading, markdown string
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
	if development.Docs == nil {
		return nil, development.Refusal("This build of Halogen holds no docs. Read them at https://halogenhq.dev.")
	}
	files, err := development.Docs()
	if err != nil {
		return nil, err
	}

	return open(files)
})

// open reads the pages that the README.md of files lists.
func open(files fs.FS) (*library, error) {
	index, err := fs.ReadFile(files, "README.md")
	if err != nil {
		return nil, err
	}
	docs := &library{}
	for line := range strings.Lines(string(index)) {
		if !strings.HasPrefix(line, "- [") {
			continue
		}
		_, linked, _ := strings.Cut(line, "](")
		file, _, _ := strings.Cut(linked, ")")
		markdown, err := fs.ReadFile(files, file)
		if err != nil {
			return nil, err
		}
		sections := sectionsOf(string(markdown))
		path := strings.TrimSuffix(strings.TrimSuffix(file, ".md"), "/index")
		docs.pages = append(docs.pages, page{path: path, title: sections[0].heading, sections: sections})
	}
	docs.entries = entriesOf(docs.pages)

	return docs, nil
}

func sectionsOf(markdown string) []section {
	var sections []section
	fence := 0
	for line := range strings.Lines(markdown) {
		text := strings.TrimSpace(line)
		backticks := len(text) - len(strings.TrimLeft(text, "`"))
		switch {
		case fence > 0:
			if backticks >= fence && backticks == len(text) {
				fence = 0
			}
		case backticks >= 3:
			fence = backticks
		default:
			marks, heading, _ := strings.Cut(line, " ")
			if marks != "" && len(marks) <= 6 && strings.Trim(marks, "#") == "" {
				sections = append(sections, section{depth: len(marks), heading: strings.TrimSpace(heading)})
				continue
			}
		}
		sections[len(sections)-1].markdown += line
	}
	for i := range sections {
		sections[i].markdown = strings.TrimSpace(sections[i].markdown)
	}

	return sections
}

func entriesOf(pages []page) []entry {
	var entries []entry
	for at, page := range pages {
		ofPage := wordSet(page.path, page.title)
		for i, section := range page.sections {
			ofText := map[string]int{}
			for _, word := range words([]rune(section.markdown), true) {
				ofText[word.text]++
			}
			entries = append(entries, entry{page: at, section: i, ofPage: ofPage, ofHeading: wordSet(section.heading), ofText: ofText})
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
	for _, word := range words([]rune(query), false) {
		if !slices.Contains(sought, word.text) {
			sought = append(sought, word.text)
		}
	}
	if len(sought) == 0 {
		return matches{}, development.Refusal("`query` holds no word to look for.")
	}
	entries := l.entries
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
		if under != "" && !isUnder(l.pages[entry.page].path, under) {
			continue
		}
		held, score := 0, 0
		for i, word := range sought {
			if place := entry.place(word); place > 0 {
				held++
				score += place * rarity[i]
			}
		}
		if held == 0 {
			continue
		}
		score *= held
		if !isAside(l.pages[entry.page].path) {
			score *= 2
		}
		found = append(found, scored{entry, score})
	}
	slices.SortStableFunc(found, func(a, b scored) int { return cmp.Compare(b.score, a.score) })
	answer := matches{Matches: []pageMatch{}}
	ofPage := map[int]int{}
	for _, entry := range found {
		ofPage[entry.page]++
		if ofPage[entry.page] > maxMatchesOfPage {
			continue
		}
		page := l.pages[entry.page]
		section := page.sections[entry.section]
		answer.Matches = append(answer.Matches, pageMatch{page.path, page.title, section.heading, excerpt(section.markdown, sought)})
		if len(answer.Matches) == maxMatches {
			break
		}
	}

	return answer, nil
}

func (l *library) read(path, heading string) (document, error) {
	at := slices.IndexFunc(l.pages, func(page page) bool { return page.path == path })
	if at < 0 {
		return document{}, development.Refusal(fmt.Sprintf("The docs have no page `%s`. Find one with `search-docs`.", path))
	}
	page := l.pages[at]
	sections := page.sections
	if heading != "" {
		start := slices.IndexFunc(sections, func(section section) bool { return strings.EqualFold(section.heading, heading) })
		if start < 0 {
			var headings []string
			for _, section := range sections {
				headings = append(headings, section.heading)
			}
			return document{}, development.Refusal(fmt.Sprintf("`%s` has no section `%s`. Its sections: %s.", path, heading, strings.Join(headings, "; ")))
		}
		end := start + 1
		for end < len(sections) && sections[end].depth > sections[start].depth {
			end++
		}
		sections = sections[start:end]
	}
	var blocks []string
	for _, section := range sections {
		blocks = append(blocks, strings.Repeat("#", section.depth)+" "+section.heading)
		if section.markdown != "" {
			blocks = append(blocks, section.markdown)
		}
	}

	return document{page.path, page.title, strings.Join(blocks, "\n\n")}, nil
}

// The pages for the authors of renderers and the guides from one minor to the
// next, which most searches don't mean.
func isAside(page string) bool {
	return strings.HasPrefix(page, "shared/") || strings.HasPrefix(page, "prologue/upgrade/")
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

// With `names`, one such as `TextInput` is a word too.
func words(text []rune, names bool) []placedWord {
	var found []placedWord
	add := func(at, end int) {
		word := strings.ToLower(string(text[at:end]))
		if len(word) > 3 && strings.HasSuffix(word, "s") && !strings.HasSuffix(word, "ss") {
			word = word[:len(word)-1]
		}
		found = append(found, placedWord{at, word})
	}
	for at := 0; at < len(text); at++ {
		if !isASCIIAlphanumeric(text[at]) {
			continue
		}
		bounds := []int{at}
		end := at + 1
		for ; end < len(text) && isASCIIAlphanumeric(text[end]); end++ {
			if unicode.IsUpper(text[end]) && !unicode.IsUpper(text[end-1]) {
				bounds = append(bounds, end)
			}
		}
		if names && len(bounds) > 1 {
			add(at, end)
		}
		for i, bound := range append(bounds[1:], end) {
			add(bounds[i], bound)
		}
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
		for _, word := range words([]rune(text), true) {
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
	for _, word := range words(text, true) {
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
