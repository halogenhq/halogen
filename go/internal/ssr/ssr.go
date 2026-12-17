// Package ssr writes what Inertia's SSR server renders the panels' pages
// with to the application's bootstrap/ssr directory, as halogen:ssr does on
// each deploy: the renderer's bundle, the panels' messages and versions, and
// the server's entry.
package ssr

import (
	"bytes"
	"encoding/json/v2"
	"errors"
	"io/fs"
	"maps"
	"os"
	"path/filepath"
	"slices"
)

// File is the renderer's bundle's file that renders the pages on the server.
const File = "ssr.js"

const (
	bundleFile = "halogen.js"
	panelsFile = "halogen.json"
	serverFile = "app.js"
)

// An application with pages of its own writes its own server, which hands Halogen's pages to halogen.js.
const panelsAlone = "import { serve } from './halogen.js';\n\nawait serve();\n"

// Rendering is what Inertia's SSR server renders one panel's pages with.
type Rendering struct {
	// Bundle is the ssr.js of the panel's renderer.
	Bundle []byte
	// Messages are the messages of each of the panel's locales, by the URL
	// that its pages load them from.
	Messages map[string]map[string]string
	// Version is the panel's asset version.
	Version string
}

// Panels is what the bundle knows of the panels that it renders: the messages
// at each URL that their pages load them from, and the asset version of each
// panel.
type Panels struct {
	Messages map[string]map[string]string `json:"messages"`
	Versions []string                     `json:"versions"`
}

// Add adds a panel's messages and its version.
func (p *Panels) Add(messages map[string]map[string]string, version string) {
	if p.Messages == nil {
		p.Messages = map[string]map[string]string{}
	}
	maps.Copy(p.Messages, messages)
	if !slices.Contains(p.Versions, version) {
		p.Versions = append(p.Versions, version)
	}
}

// Write writes the files under base, the application's base path, and
// reports whether the application has a server of its own, which it keeps.
func Write(base string, renderer []byte, panels Panels) (isOwnServer bool, err error) {
	written, err := json.Marshal(panels, json.Deterministic(true))
	if err != nil {
		return false, err
	}
	directory := filepath.Join(base, "bootstrap", "ssr")
	if err := os.MkdirAll(directory, 0o755); err != nil {
		return false, err
	}
	if err := os.WriteFile(filepath.Join(directory, bundleFile), renderer, 0o644); err != nil {
		return false, err
	}
	if err := os.WriteFile(filepath.Join(directory, panelsFile), written, 0o644); err != nil {
		return false, err
	}
	server := filepath.Join(directory, serverFile)
	switch content, err := os.ReadFile(server); {
	case err == nil:
		return string(content) != panelsAlone, nil
	case !errors.Is(err, fs.ErrNotExist):
		return false, err
	}

	return false, os.WriteFile(server, []byte(panelsAlone), 0o644)
}

// IsWritten reports whether the files under base render panels with renderer.
func IsWritten(base string, renderer []byte, panels Panels) bool {
	directory := filepath.Join(base, "bootstrap", "ssr")
	content, err := os.ReadFile(filepath.Join(directory, panelsFile))
	if err != nil {
		return false
	}
	var written Panels
	if err := json.Unmarshal(content, &written); err != nil {
		return false
	}
	for url := range panels.Messages {
		if _, ok := written.Messages[url]; !ok {
			return false
		}
	}
	for _, version := range panels.Versions {
		if !slices.Contains(written.Versions, version) {
			return false
		}
	}
	bundle, err := os.ReadFile(filepath.Join(directory, bundleFile))
	if err != nil || !bytes.Equal(bundle, renderer) {
		return false
	}
	_, err = os.Stat(filepath.Join(directory, serverFile))

	return err == nil
}
