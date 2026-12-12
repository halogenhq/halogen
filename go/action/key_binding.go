package action

import (
	"slices"
	"strings"
)

// Key is a key that a KeyBinding presses, named as UI SDK's shortcuts name
// it.
type Key string

// The keys that a binding presses.
const (
	KeyA         Key = "a"
	KeyB         Key = "b"
	KeyC         Key = "c"
	KeyD         Key = "d"
	KeyE         Key = "e"
	KeyF         Key = "f"
	KeyG         Key = "g"
	KeyH         Key = "h"
	KeyI         Key = "i"
	KeyJ         Key = "j"
	KeyK         Key = "k"
	KeyL         Key = "l"
	KeyM         Key = "m"
	KeyN         Key = "n"
	KeyO         Key = "o"
	KeyP         Key = "p"
	KeyQ         Key = "q"
	KeyR         Key = "r"
	KeyS         Key = "s"
	KeyT         Key = "t"
	KeyU         Key = "u"
	KeyV         Key = "v"
	KeyW         Key = "w"
	KeyX         Key = "x"
	KeyY         Key = "y"
	KeyZ         Key = "z"
	Key0         Key = "0"
	Key1         Key = "1"
	Key2         Key = "2"
	Key3         Key = "3"
	Key4         Key = "4"
	Key5         Key = "5"
	Key6         Key = "6"
	Key7         Key = "7"
	Key8         Key = "8"
	Key9         Key = "9"
	KeyEnter     Key = "enter"
	KeyBackspace Key = "backspace"
	KeyDelete    Key = "delete"
	KeyComma     Key = ","
	KeyPeriod    Key = "."
	KeySlash     Key = "/"
)

// keys are the keys in the order that bindings sort by.
var keys = []Key{KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ, Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9, KeyEnter, KeyBackspace, KeyDelete, KeyComma, KeyPeriod, KeySlash}

// KeyBinding is a keyboard shortcut: a Key with the modifiers held while it
// is pressed, as UI SDK writes it, the modifiers in the order mod, alt and
// shift, then the key, such as mod+shift+p. mod is ⌘ on Apple devices and
// Ctrl elsewhere. Shift with / is ?, the character it types, unless Alt is
// held too.
type KeyBinding struct {
	primary, alt, shift bool
	key                 Key
}

// NewKeyBinding returns the shortcut of key alone, such as a. A shortcut of
// a character key alone doesn't run while the focus is in a field, and each
// user can turn such shortcuts off (WCAG 2.1.4).
func NewKeyBinding(key Key) KeyBinding {
	return KeyBinding{key: key}
}

// Primary returns the shortcut with the platform's primary modifier held
// too, ⌘ on Apple devices and Ctrl elsewhere, such as mod+s.
func (b KeyBinding) Primary() KeyBinding {
	b.primary = true

	return b
}

// Alt returns the shortcut with Alt, ⌥ on Apple devices, held too.
func (b KeyBinding) Alt() KeyBinding {
	b.alt = true

	return b
}

// Shift returns the shortcut with Shift held too.
func (b KeyBinding) Shift() KeyBinding {
	b.shift = true

	return b
}

// String returns the shortcut as UI SDK writes it, such as mod+shift+p.
func (b KeyBinding) String() string {
	question := b.shift && !b.alt && b.key == KeySlash
	var written strings.Builder
	for _, held := range []struct {
		on   bool
		name string
	}{{b.primary, "mod+"}, {b.alt, "alt+"}, {b.shift && !question, "shift+"}} {
		if held.on {
			written.WriteString(held.name)
		}
	}
	if question {
		written.WriteString("?")
	} else {
		written.WriteString(string(b.key))
	}

	return written.String()
}

// compare orders bindings as they are written into the action's schema: by
// their modifiers, then their key.
func (b KeyBinding) compare(other KeyBinding) int {
	flags := func(b KeyBinding) int {
		rank := 0
		for _, held := range []bool{b.primary, b.alt, b.shift} {
			rank <<= 1
			if held {
				rank |= 1
			}
		}
		return rank
	}
	if order := flags(b) - flags(other); order != 0 {
		return order
	}

	return slices.Index(keys, b.key) - slices.Index(keys, other.key)
}

// written returns bindings as the action's schema holds them, in one
// string, each apart by a space, sorted with each once.
func written(bindings []KeyBinding) string {
	bindings = slices.Clone(bindings)
	slices.SortFunc(bindings, KeyBinding.compare)
	bindings = slices.Compact(bindings)
	shortcuts := make([]string, len(bindings))
	for i, binding := range bindings {
		shortcuts[i] = binding.String()
	}

	return strings.Join(shortcuts, " ")
}
