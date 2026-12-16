// Package stylesheet reads of a theme's stylesheets what the panel and the
// test kit check: the custom properties that they set, the files that they
// load and what their rules select.
package stylesheet

import (
	"slices"
	"strconv"
	"strings"
	"unicode"

	"github.com/tdewolff/parse/v2"
	"github.com/tdewolff/parse/v2/css"
)

// Sheet is what a stylesheet sets, loads and selects.
type Sheet struct {
	// Path is the stylesheet's path among its theme's files.
	Path string
	// Rules are the rules outside any other block, such as a media query's.
	Rules []Rule
	// Properties are the custom properties that any block sets, in order.
	Properties []string
	// Loads are the URLs that the stylesheet loads.
	Loads []Load
	// Selected is what the selectors of any block's rules name of the page.
	Selected []Selected
}

// Rule is a rule with the custom properties that it sets.
type Rule struct {
	// Selectors are the rule's selectors without their whitespace and
	// quotes, such as [data-halogen-density=compact].
	Selectors    []string
	Declarations []Declaration
}

// Declaration is a custom property, such as --radius, and its value.
type Declaration struct {
	Name, Value string
}

// Load is a URL that a stylesheet loads, with the directive of a Content
// Security Policy that governs it: style-src, font-src or img-src.
type Load struct {
	Directive, URL string
}

// Kind is what a selector's name stands for.
type Kind int

// What a selector names.
const (
	Attribute Kind = iota
	Class
	ID
	Element
)

// Selected is a name that a rule's selector reads of the page.
type Selected struct {
	Kind Kind
	Name string
}

type block int

const (
	style block = iota
	fontFace
	keyframes
)

type reader struct {
	sheet  *Sheet
	tokens []css.Token
	at     int
}

// Parse reads content, the stylesheet at path. It skips what doesn't parse,
// as a browser does.
func Parse(path, content string) *Sheet {
	r := &reader{sheet: &Sheet{Path: path}}
	lexer := css.NewLexer(parse.NewInputString(content))
	for {
		kind, data := lexer.Next()
		if kind == css.ErrorToken {
			break
		}
		if kind != css.CommentToken {
			r.tokens = append(r.tokens, css.Token{TokenType: kind, Data: data})
		}
	}
	r.block(style, &Rule{}, false)

	return r.sheet
}

// Reads the items of the stylesheet, or those of a block up to its closing brace.
func (r *reader) block(kind block, rule *Rule, nested bool) {
	for r.at < len(r.tokens) {
		switch r.tokens[r.at].TokenType {
		case css.WhitespaceToken, css.SemicolonToken, css.CDOToken, css.CDCToken:
			r.at++
		case css.RightBraceToken:
			r.at++
			if nested {
				return
			}
		case css.AtKeywordToken:
			r.atRule()
		default:
			r.item(kind, rule, nested)
		}
	}
}

// Takes the tokens up to the first of ends outside any brackets, which it leaves to read.
func (r *reader) until(ends ...css.TokenType) []css.Token {
	start, depth := r.at, 0
	for ; r.at < len(r.tokens); r.at++ {
		kind := r.tokens[r.at].TokenType
		if depth == 0 && slices.Contains(ends, kind) {
			break
		}
		depth = max(0, depth+nesting(kind))
	}

	return r.tokens[start:r.at]
}

func nesting(kind css.TokenType) int {
	switch kind {
	case css.LeftParenthesisToken, css.FunctionToken, css.LeftBracketToken, css.LeftBraceToken:
		return 1
	case css.RightParenthesisToken, css.RightBracketToken, css.RightBraceToken:
		return -1
	default:
		return 0
	}
}

func (r *reader) opensBlock() bool {
	if r.at == len(r.tokens) || r.tokens[r.at].TokenType != css.LeftBraceToken {
		return false
	}
	r.at++

	return true
}

func (r *reader) atRule() {
	name := strings.ToLower(unescape(string(r.tokens[r.at].Data[1:])))
	r.at++
	prelude := r.until(css.LeftBraceToken, css.SemicolonToken, css.RightBraceToken)
	if !r.opensBlock() {
		if name == "import" {
			r.sheet.imports(prelude)
		}

		return
	}
	kind := style
	switch {
	case name == "font-face":
		kind = fontFace
	case strings.HasSuffix(name, "keyframes"):
		kind = keyframes
	}
	r.block(kind, &Rule{}, true)
}

func (r *reader) item(kind block, rule *Rule, nested bool) {
	ends := []css.TokenType{css.LeftBraceToken}
	if nested {
		// A custom property's value may hold a block of its own.
		if name, isDeclared := declared(r.tokens[r.at:]); isDeclared && strings.HasPrefix(name, "--") {
			r.sheet.declare(r.until(css.SemicolonToken, css.RightBraceToken), kind, rule)

			return
		}
		ends = append(ends, css.SemicolonToken, css.RightBraceToken)
	}
	prelude := r.until(ends...)
	if !r.opensBlock() {
		r.sheet.declare(prelude, kind, rule)

		return
	}
	own := Rule{Selectors: selectors(prelude)}
	// A keyframe's from names no element.
	if kind != keyframes {
		r.sheet.selects(prelude)
	}
	r.block(kind, &own, true)
	if !nested {
		r.sheet.Rules = append(r.sheet.Rules, own)
	}
}

// The name of the declaration that tokens start with, and whether they start with one.
func declared(tokens []css.Token) (string, bool) {
	if len(tokens) == 0 || tokens[0].TokenType != css.IdentToken && tokens[0].TokenType != css.CustomPropertyNameToken {
		return "", false
	}
	rest := trimSpace(tokens[1:])

	return unescape(string(tokens[0].Data)), len(rest) > 0 && rest[0].TokenType == css.ColonToken
}

func trimSpace(tokens []css.Token) []css.Token {
	for len(tokens) > 0 && tokens[0].TokenType == css.WhitespaceToken {
		tokens = tokens[1:]
	}

	return tokens
}

func (s *Sheet) declare(tokens []css.Token, kind block, rule *Rule) {
	name, ok := declared(tokens)
	if !ok {
		return
	}
	value := trimSpace(tokens[1:])[1:]
	directive := "img-src"
	if kind == fontFace && strings.EqualFold(name, "src") {
		directive = "font-src"
	}
	for i, token := range value {
		switch token.TokenType {
		case css.URLToken:
			s.Loads = append(s.Loads, Load{directive, urlOf(token)})
		case css.FunctionToken:
			if inside := trimSpace(value[i+1:]); strings.EqualFold(string(token.Data), "src(") && len(inside) > 0 && inside[0].TokenType == css.StringToken {
				s.Loads = append(s.Loads, Load{directive, text(inside[0])})
			}
		}
	}
	if strings.HasPrefix(name, "--") {
		s.Properties = append(s.Properties, name)
		rule.Declarations = append(rule.Declarations, Declaration{name, withoutImportant(source(value))})
	}
}

func (s *Sheet) imports(prelude []css.Token) {
	prelude = trimSpace(prelude)
	if len(prelude) == 0 {
		return
	}
	switch prelude[0].TokenType {
	case css.URLToken:
		s.Loads = append(s.Loads, Load{"style-src", urlOf(prelude[0])})
	case css.StringToken:
		s.Loads = append(s.Loads, Load{"style-src", text(prelude[0])})
	}
}

var selectorFunctions = []string{"is", "not", "where", "has", "host", "host-context"}

func (s *Sheet) selects(prelude []css.Token) {
	isPseudo, isClass := false, false
	for i := 0; i < len(prelude); i++ {
		token := prelude[i]
		name := unescape(string(token.Data))
		switch token.TokenType {
		case css.WhitespaceToken:
			continue
		case css.ColonToken:
			isPseudo = true

			continue
		case css.DelimToken:
			if name == "." {
				isClass = true

				continue
			}
		case css.IdentToken, css.CustomPropertyNameToken:
			switch {
			case isClass:
				s.Selected = append(s.Selected, Selected{Class, name})
			case !isPseudo:
				s.Selected = append(s.Selected, Selected{Element, name})
			}
		case css.HashToken:
			s.Selected = append(s.Selected, Selected{ID, name[1:]})
		case css.LeftBracketToken:
			if inside := trimSpace(prelude[i+1:]); len(inside) > 0 && inside[0].TokenType == css.IdentToken {
				s.Selected = append(s.Selected, Selected{Attribute, unescape(string(inside[0].Data))})
			}
			i = closing(prelude, i)
		case css.FunctionToken:
			if !slices.Contains(selectorFunctions, strings.ToLower(strings.TrimSuffix(name, "("))) {
				i = closing(prelude, i)
			}
		}
		isPseudo, isClass = false, false
	}
}

// The index of the bracket that closes the one at open, or the last index.
func closing(tokens []css.Token, open int) int {
	depth := 0
	for i := open; i < len(tokens); i++ {
		if depth += nesting(tokens[i].TokenType); depth == 0 {
			return i
		}
	}

	return len(tokens) - 1
}

func selectors(prelude []css.Token) []string {
	return strings.Split(strings.Map(func(r rune) rune {
		if unicode.IsSpace(r) || r == '\'' || r == '"' {
			return -1
		}

		return r
	}, source(prelude)), ",")
}

func source(tokens []css.Token) string {
	var text strings.Builder
	for _, token := range tokens {
		text.Write(token.Data)
	}

	return strings.TrimSpace(text.String())
}

func withoutImportant(value string) string {
	if at := strings.LastIndexByte(value, '!'); at >= 0 && strings.EqualFold(strings.TrimSpace(value[at+1:]), "important") {
		return strings.TrimSpace(value[:at])
	}

	return value
}

func urlOf(token css.Token) string {
	_, inside, _ := strings.Cut(string(token.Data), "(")
	inside = strings.TrimSpace(strings.TrimSuffix(inside, ")"))
	if inside != "" && (inside[0] == '"' || inside[0] == '\'') {
		return text(css.Token{Data: []byte(inside)})
	}

	return unescape(inside)
}

func text(quoted css.Token) string {
	inside := string(quoted.Data[1:])

	return unescape(strings.TrimSuffix(inside, string(quoted.Data[:1])))
}

func unescape(text string) string {
	var plain strings.Builder
	for {
		before, after, found := strings.Cut(text, `\`)
		plain.WriteString(before)
		if !found || after == "" {
			return plain.String()
		}
		digits := 0
		for digits < min(6, len(after)) && strings.IndexByte("0123456789abcdefABCDEF", after[digits]) >= 0 {
			digits++
		}
		switch {
		case digits > 0:
			code, _ := strconv.ParseUint(after[:digits], 16, 32)
			plain.WriteRune(rune(code))
			text = after[digits:]
			if text != "" && strings.IndexByte(" \t\r\n\f", text[0]) >= 0 {
				text = text[1:]
			}
		case after[0] == '\n':
			text = after[1:]
		default:
			plain.WriteByte(after[0])
			text = after[1:]
		}
	}
}
