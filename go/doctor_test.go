package halogen_test

import (
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

// checkup returns the findings of panel's checkup in an application whose
// local disk change sets.
func checkup(t *testing.T, panel *halogen.Panel[user], local func(disk *config.LocalDisk)) []string {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	options := laravel.Options{Packages: []laravel.Package{panel.Renderer(renderer), renderer}}
	client := laraveltest.New(t, options, laraveltest.FakeDisk("local"), laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		configure := options.Configure
		options.Configure = func(cfg *config.Config, env *config.Env) {
			if configure != nil {
				configure(cfg, env)
			}
			disk := cfg.Filesystems.Disks["local"].(config.LocalDisk)
			local(&disk)
			cfg.Filesystems.Disks["local"] = disk
		}
	}))
	report, err := panel.Checkup(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return report.Findings
}

func TestTheDoctorWritesToTheFilesDiskAndFindsAPublicOne(t *testing.T) {
	writable := checkup(t, halogen.NewPanel("admin", everyone()).FilesDisk("local"), func(*config.LocalDisk) {})
	if len(writable) != 0 {
		t.Errorf("a writable files disk is found with %q", writable)
	}

	file := filepath.Join(t.TempDir(), "storage")
	if err := os.WriteFile(file, nil, 0o644); err != nil {
		t.Fatal(err)
	}
	unwritable := checkup(t, halogen.NewPanel("admin", everyone()).FilesDisk("local"), func(disk *config.LocalDisk) { disk.Root = file })
	if !slices.ContainsFunc(unwritable, func(finding string) bool {
		return strings.HasPrefix(finding, "The panel's files disk `local` can't be written to: ")
	}) {
		t.Errorf("a files disk under a file is found with %q", unwritable)
	}

	public := checkup(t, halogen.NewPanel("admin", everyone()).FilesDisk("local").AllowPublicFilesDisk(), func(*config.LocalDisk) {})
	if !slices.Equal(public, []string{"AllowPublicFilesDisk lets anyone with a link download the uploads, exports and failed import rows."}) {
		t.Errorf("a panel that allows a public files disk is found with %q", public)
	}
}
