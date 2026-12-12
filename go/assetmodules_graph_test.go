package halogen

import (
	"slices"
	"testing"
)

func TestAModulesGraphFollowsItsRelativeImportsOutsideComments(t *testing.T) {
	code := `import a from './a.js';
export { b } from "../lib/b.js";
const c = () => import( './c.js?v=1' );
// import d from './d.js';
/* import e from './e.js'; */
const f = './f.js';
import x from 'lodash';
const g = import(` + "`./g-${name}.js`" + `);
reimport('./h.js');`
	if got, want := relativeImports(code), []string{"./a.js", "../lib/b.js", "./c.js?v=1"}; !slices.Equal(got, want) {
		t.Errorf("the imports are %v, not %v", got, want)
	}
	for specifier, want := range map[string]string{"./a.js": "build/a.js", "../lib/b.js": "lib/b.js", "./c.js?v=1#x": "build/c.js"} {
		if got, ok := resolveImport("build/extensions.js", specifier); !ok || got != want {
			t.Errorf("%s resolves to %q, not %q", specifier, got, want)
		}
	}
	if _, ok := resolveImport("extensions.js", "../outside.js"); ok {
		t.Error("an import that leaves the module's directory resolves")
	}
}
