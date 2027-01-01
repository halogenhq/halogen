package signature_test

import (
	"encoding/json/v2"
	"os"
	"regexp"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/sqlite"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	signature "github.com/halogenhq/halogen-signature/go"
)

func TestThePluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, panel(), "signature", os.DirFS("resources/js/halogen"))
}

func TestThePanelServesThePluginsModule(t *testing.T) {
	newApp(t, panel(), integers).Get("/vendor/signature-panel/signature.js").AssertOK()
}

func TestThePicturesNeedAPrivateDiskThatSignsURLs(t *testing.T) {
	for name, test := range map[string]struct {
		disk string
		want string
	}{
		"of everybody":     {"public", `anybody reads the files of the disk "public"`},
		"set to be public": {"open", `anybody reads the files of the disk "open"`},
		"without links":    {"vault", `the disk "vault" signs no URLs without a Mount`},
		"without settings": {"gone", `the application has no disk named "gone"`},
	} {
		t.Run(name, func(t *testing.T) {
			admin := halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(signature.NewPlugin[user]().Disk(test.disk))
			_, err := laravel.New(laravel.Options{
				Drivers:  []db.Driver{sqlite.Driver},
				Packages: []laravel.Package{admin},
				Configure: func(cfg *config.Config, _ *config.Env) {
					cfg.Filesystems.Disks["vault"] = config.LocalDisk{Root: t.TempDir()}
					cfg.Filesystems.Disks["open"] = config.LocalDisk{Root: t.TempDir(), Mount: "/open", Public: true}
				},
			})
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the application boots with %v, which doesn't say %q", err, test.want)
			}
		})
	}
}

func TestTheWordsAreInVietnamese(t *testing.T) {
	file, err := os.ReadFile("lang/vi.json")
	if err != nil {
		t.Fatal(err)
	}
	var words map[string]string
	if err := json.Unmarshal(file, &words); err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"props.go", "signature.go"} {
		source, err := os.ReadFile(name)
		if err != nil {
			t.Fatal(err)
		}
		for _, found := range regexp.MustCompile(`(?:LabelOf\(|TrueLabel\(|FalseLabel\(|lang\.Get\(ctx, )"([^"]+)"`).FindAllStringSubmatch(string(source), -1) {
			if words[found[1]] == "" {
				t.Errorf("%q has no Vietnamese", found[1])
			}
		}
	}
}
