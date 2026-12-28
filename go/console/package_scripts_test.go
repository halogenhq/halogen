package console

import (
	"encoding/json/v2"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strings"
	"testing"

	"halogenhq.dev/halogen/halogentest"
)

func TestTheGeneratorsWriteTheScriptsThatEveryImplementationWrites(t *testing.T) {
	file, err := os.ReadFile("../../conformance/vectors/package-scripts.json")
	if err != nil {
		t.Fatal(err)
	}
	renderer := halogentest.NewFixtureRenderer().Bundle().Package
	var vectors struct {
		Cases []struct {
			Name      string         `json:"name"`
			For       string         `json:"for"`
			Manifest  map[string]any `json:"manifest"`
			Written   map[string]any `json:"written"`
			Unchained []string       `json:"unchained"`
			Install   []string       `json:"install"`
		} `json:"cases"`
	}
	if err := json.Unmarshal([]byte(strings.ReplaceAll(string(file), "@acme/renderer", renderer)), &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("package-scripts.json has no cases")
	}
	installs := regexp.MustCompile("npm install --save-dev ([^`]+)`")
	leaves := regexp.MustCompile("to the end of the `([^`]+)` script")
	for _, test := range vectors.Cases {
		t.Run(test.Name, func(t *testing.T) {
			client, base := application(t)
			files := map[string]string{"stubs/halogen/extensions.vite.config.stub": "import plugin from '@acme/plugin';\nimport { defineConfig } from 'vite';\n"}
			if test.Manifest != nil {
				manifest, err := json.Marshal(test.Manifest)
				if err != nil {
					t.Fatal(err)
				}
				files[packageManifest] = string(manifest)
			}
			if test.For == "next" {
				files[extensionsEntry] = ""
			}
			for name, text := range files {
				file := filepath.Join(base, name)
				if err := os.MkdirAll(filepath.Dir(file), 0o755); err != nil {
					t.Fatal(err)
				}
				if err := os.WriteFile(file, []byte(text), 0o644); err != nil {
					t.Fatal(err)
				}
			}
			command := "make:halogen-component Rates"
			if test.For == "theme" {
				command = "make:halogen-theme"
			}
			said := client.Command(command).AssertSuccessful().Stderr

			var written map[string]any
			if err := json.Unmarshal([]byte(read(t, base, packageManifest)), &written); err != nil {
				t.Fatal(err)
			}
			if !reflect.DeepEqual(written, test.Written) {
				t.Errorf("package.json is %v, not %v", written, test.Written)
			}
			install := []string{}
			if named := installs.FindStringSubmatch(said); named != nil {
				install = strings.Fields(named[1])
			}
			if !reflect.DeepEqual(install, test.Install) {
				t.Errorf("it installs %v, not %v", install, test.Install)
			}
			unchained := []string{}
			for _, left := range leaves.FindAllStringSubmatch(said, -1) {
				unchained = append(unchained, left[1])
			}
			if !reflect.DeepEqual(unchained, test.Unchained) {
				t.Errorf("it leaves %v to a person, not %v", unchained, test.Unchained)
			}
		})
	}
}
