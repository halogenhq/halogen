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
	"go.laravel.com/laraveltest"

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
		"of itself":        {"loop", `the disk "loop" reads through itself`},
	} {
		t.Run(name, func(t *testing.T) {
			admin := halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(signature.NewPlugin[user]().Disk(test.disk))
			_, err := laravel.New(laravel.Options{
				Drivers:  []db.Driver{sqlite.Driver},
				Packages: []laravel.Package{admin},
				Configure: func(cfg *config.Config, _ *config.Env) {
					cfg.Filesystems.Disks["vault"] = config.LocalDisk{Root: t.TempDir()}
					cfg.Filesystems.Disks["loop"] = config.ReadThroughDisk{Primary: "local", Fallback: "loop"}
					cfg.Filesystems.Disks["open"] = config.LocalDisk{Root: t.TempDir(), Mount: "/open", Public: true}
				},
			})
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the application boots with %v, which doesn't say %q", err, test.want)
			}
		})
	}
}

// A bucket behind a CDN is private where its policy says so.
func TestThePanelAllowsTheAddressOfThePicturesBucket(t *testing.T) {
	for name, test := range map[string]struct {
		plugin *signature.Plugin[user]
		disk   string
	}{
		"by its name":         {signature.NewPlugin[user]().Disk("s3"), "local"},
		"as the default disk": {signature.NewPlugin[user](), "s3"},
	} {
		t.Run(name, func(t *testing.T) {
			admin := halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(test.plugin).Resources(deliveries())
			client := newApp(t, admin, integers, laraveltest.Env(map[string]string{
				"FILESYSTEM_DISK":       test.disk,
				"AWS_BUCKET":            "deliveries",
				"AWS_DEFAULT_REGION":    "eu-west-1",
				"AWS_ACCESS_KEY_ID":     "key",
				"AWS_SECRET_ACCESS_KEY": "secret",
				"AWS_URL":               "https://cdn.example.com",
			}))
			policy := browser(client, &ada).Get("/admin/deliveries").AssertOK().Header.Get("Content-Security-Policy")
			_, images, _ := strings.Cut(policy, "img-src ")
			images, _, _ = strings.Cut(images, ";")
			for _, address := range []string{"https://cdn.example.com", "https://deliveries.s3.eu-west-1.amazonaws.com"} {
				if !strings.Contains(images, address) {
					t.Errorf("the panel's images come from %s, without %s", images, address)
				}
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
