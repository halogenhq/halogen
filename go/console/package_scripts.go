package console

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"go.laravel.com/console"
)

const (
	packageManifest = "package.json"
	typesCommand    = `json2ts -i "resources/js/halogen/*.schema.json" -o resources/js/halogen --unreachableDefinitions`
	typesPackage    = "json-schema-to-typescript"
)

// packageScripts is what a generator adds to the application's package.json. Vite empties public/build, so each build of
// the application ends with the one that `build` names.
type packageScripts struct {
	scripts  [][2]string
	build    string
	packages []string
}

// The commands after which public/build holds the application's own files.
var applicationBuilds = []string{"vite build", "vite build --ssr", "vp build", "vp build --ssr", "npm run build:halogen", "npm run build:halogen-theme"}

func (p packageScripts) write(c *console.Console, base string) error {
	file := filepath.Join(base, packageManifest)
	source, err := os.ReadFile(file)
	if errors.Is(err, fs.ErrNotExist) {
		source, err = []byte("{\n  \"private\": true,\n  \"type\": \"module\"\n}\n"), nil
	}
	if err != nil {
		return err
	}
	members, err := objectMembers(source)
	if err != nil {
		return fmt.Errorf("%s isn't a JSON object: %w", packageManifest, err)
	}
	at := memberAt(members, "scripts")
	var scripts []objectMember
	if at >= 0 {
		if scripts, err = objectMembers(members[at].value); err != nil {
			return fmt.Errorf("the scripts of %s aren't an object: %w", packageManifest, err)
		}
	}
	installed, err := installedPackages(members)
	if err != nil {
		return err
	}

	var chained, unchained, added []string
	set := func(name, command string) error {
		value, err := jsontext.AppendQuote(nil, command)
		if err != nil {
			return err
		}
		if at := memberAt(scripts, name); at >= 0 {
			scripts[at].value = value
		} else {
			scripts = append(scripts, objectMember{name: name, value: value})
		}
		return nil
	}
	if p.build != "" {
		for _, name := range []string{"build", "build:ssr"} {
			switch command, ends := p.chain(name, scripts); {
			case !ends:
				unchained = append(unchained, name)
			case command != "":
				if err := set(name, command); err != nil {
					return err
				}
				chained = append(chained, name)
			}
		}
	}
	for _, script := range p.scripts {
		if memberAt(scripts, script[0]) >= 0 {
			continue
		}
		command := script[1]
		// Vite+ takes the place of the vite package, and has its commands as vp.
		if rest, found := strings.CutPrefix(command, "vite "); found && slices.Contains(installed, "vite-plus") {
			command = "vp " + rest
		}
		if err := set(script[0], command); err != nil {
			return err
		}
		added = append(added, "`"+script[0]+"`")
	}
	if len(chained)+len(added) > 0 {
		if err := writeScripts(file, source, members, at, scripts); err != nil {
			return err
		}
	}

	if len(added) > 0 {
		c.Successf("Added %s to the scripts of `%s`.", strings.Join(added, ", "), packageManifest)
	}
	if missing := slices.DeleteFunc(slices.Clone(p.packages), func(name string) bool { return slices.Contains(installed, name) }); len(missing) > 0 {
		c.Infof("Install what the scripts need: `npm install --save-dev %s`.", strings.Join(missing, " "))
	}
	if p.build != "" {
		if len(chained) > 0 {
			c.Successf("Added `npm run %s` to `%s` in `%s`.", p.build, strings.Join(chained, "` and `"), packageManifest)
		}
		c.Infof("Build the panel's files: `npm run %s`.", p.build)
	}
	for _, name := range unchained {
		c.Warnf("Add `&& npm run %s` to the end of the `%s` script in `%s`, since a build of the application empties `public/build`.", p.build, name, packageManifest)
	}

	return nil
}

// chain returns the command that `name` becomes, or none where it stays as it is, and whether it runs the build.
func (p packageScripts) chain(name string, scripts []objectMember) (string, bool) {
	run := "npm run " + p.build
	at := memberAt(scripts, name)
	if at < 0 {
		if name == "build" {
			return run, true
		}

		return "", true
	}
	var script string
	if err := json.Unmarshal(scripts[at].value, &script); err != nil {
		return "", false
	}
	commands := strings.Split(script, "&&")
	for i := range commands {
		commands[i] = strings.TrimSpace(commands[i])
	}
	switch {
	case slices.Contains(strings.Fields(script), p.build), name != "build" && slices.Contains(commands, "npm run build"):
		return "", true
	case slices.Contains(applicationBuilds, commands[len(commands)-1]):
		return script + " && " + run, true
	}

	return "", false
}

func installedPackages(manifest []objectMember) ([]string, error) {
	var names []string
	for _, list := range []string{"dependencies", "devDependencies"} {
		at := memberAt(manifest, list)
		if at < 0 {
			continue
		}
		packages, err := objectMembers(manifest[at].value)
		if err != nil {
			return nil, fmt.Errorf("the %s of %s aren't an object: %w", list, packageManifest, err)
		}
		for _, member := range packages {
			names = append(names, member.name)
		}
	}

	return names, nil
}

func writeScripts(file string, source []byte, members []objectMember, at int, scripts []objectMember) error {
	encoded, err := encodeObject(scripts, "")
	if err != nil {
		return err
	}
	if at >= 0 {
		members[at].value = encoded
	} else {
		members = append(members, objectMember{name: "scripts", value: encoded})
	}
	indent := "  "
	if lines := strings.SplitN(string(source), "\n", 3); len(lines) > 1 {
		if lead := lines[1][:len(lines[1])-len(strings.TrimLeft(lines[1], " \t"))]; lead != "" {
			indent = lead
		}
	}
	out, err := encodeObject(members, indent)
	if err != nil {
		return err
	}

	return os.WriteFile(file, append(out, '\n'), 0o644)
}

type objectMember struct {
	name  string
	value jsontext.Value
}

func memberAt(members []objectMember, name string) int {
	return slices.IndexFunc(members, func(member objectMember) bool { return member.name == name })
}

func objectMembers(data []byte) ([]objectMember, error) {
	decoder := jsontext.NewDecoder(bytes.NewReader(data))
	if token, err := decoder.ReadToken(); err != nil || token.Kind() != '{' {
		return nil, errors.Join(errors.New("not an object"), err)
	}
	var members []objectMember
	for decoder.PeekKind() != '}' {
		token, err := decoder.ReadToken()
		if err != nil {
			return nil, err
		}
		// A token holds until the decoder's next read.
		name := token.String()
		value, err := decoder.ReadValue()
		if err != nil {
			return nil, err
		}
		members = append(members, objectMember{name: name, value: value.Clone()})
	}

	return members, nil
}

func encodeObject(members []objectMember, indent string) (jsontext.Value, error) {
	var out bytes.Buffer
	options := []jsontext.Options{jsontext.SpaceAfterColon(true)}
	if indent != "" {
		options = append(options, jsontext.WithIndent(indent))
	}
	encoder := jsontext.NewEncoder(&out, options...)
	if err := encoder.WriteToken(jsontext.BeginObject); err != nil {
		return nil, err
	}
	for _, member := range members {
		if err := encoder.WriteToken(jsontext.String(member.name)); err != nil {
			return nil, err
		}
		if err := encoder.WriteValue(member.value); err != nil {
			return nil, err
		}
	}
	if err := encoder.WriteToken(jsontext.EndObject); err != nil {
		return nil, err
	}

	return jsontext.Value(bytes.TrimRight(out.Bytes(), "\n")), nil
}
