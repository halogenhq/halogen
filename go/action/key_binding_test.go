package action

import "testing"

func TestAKeyBindingIsWrittenAsUISDKWritesItsShortcuts(t *testing.T) {
	for binding, want := range map[KeyBinding]string{
		NewKeyBinding(KeyS).Primary():           "mod+s",
		NewKeyBinding(KeyP).Shift().Primary():   "mod+shift+p",
		NewKeyBinding(KeyA):                     "a",
		NewKeyBinding(KeySlash).Shift():         "?",
		NewKeyBinding(KeySlash).Alt().Shift():   "alt+shift+/",
		NewKeyBinding(KeyEnter).Primary().Alt(): "mod+alt+enter",
		NewKeyBinding(Key9).Alt():               "alt+9",
	} {
		if got := binding.String(); got != want {
			t.Errorf("the binding is written %s, not %s", got, want)
		}
	}
	if got := written([]KeyBinding{NewKeyBinding(KeyP).Primary().Shift(), NewKeyBinding(KeyP), NewKeyBinding(KeyP)}); got != "p mod+shift+p" {
		t.Errorf("the bindings are written %q", got)
	}
}
