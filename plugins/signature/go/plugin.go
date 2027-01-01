// Package signature signs the records of a Halogen panel: a field and an
// input of an action's modal in which somebody draws or types a signature on
// a colleague's device, an entry, a column and a filter. It records that
// somebody signed, and doesn't prove who.
//
// A model that is signed has a field that no column holds, and [Signature]
// names the signature:
//
//	type Delivery struct {
//		ID      int64            `json:"id"`
//		Title   string           `json:"title"`
//		Receipt *signature.Value `json:"receipt" db:"-"`
//	}
//
//	func Receipt() *signature.Signature[models.Delivery] {
//		return signature.New[models.Delivery]("receipt").
//			Label("Received by").
//			Statement("I received the parcels in good order.").
//			ClearableFor(policies.ClearSignature)
//	}
//
//	form.New(form.NewTextInput(&d.Title), Receipt().Field(&d.Receipt))
//	entries.New(Receipt().Entry(&d.Receipt))
//	table.New(Receipt().Column()).Filters(Receipt().Filter[models.User]())
//
// The panel lists the plugin:
//
//	halogen.NewPanel("admin", policies.ViewPanel).Plugins(
//		signature.NewPlugin[models.User]().Disk("local").Owner[models.Delivery](),
//	)
//
// The application makes the table halogen_signatures, whose migration the
// README has. The plugin speaks English and Vietnamese, and the
// application's language files reword it or add a language.
package signature

import (
	"cmp"
	"context"
	"embed"
	"fmt"
	"io/fs"
	"strconv"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
)

//go:embed lang/*.json
var langFiles embed.FS

//go:embed all:dist
var dist embed.FS

// fs.Sub fails only on a path that isn't valid, which these aren't.
var (
	translations, _ = fs.Sub(langFiles, "lang")
	bundle, _       = fs.Sub(dist, "dist")
)

// The elements of the plugin's asset module.
const (
	padComponent   = "SignaturePad"
	entryComponent = "SignatureEntry"
)

const defaultDirectory = "signatures"

// Plugin is what [Signature] needs of the panels whose users are U: its
// elements, the disk of the pictures and the models that are signed.
type Plugin[U auth.Authenticatable] struct {
	disk      string
	directory string
	owners    []laravel.Listener
}

// NewPlugin returns the plugin, which a panel lists with Plugins. Where
// several panels do, the first one's settings count, so give each the same.
func NewPlugin[U auth.Authenticatable]() *Plugin[U] {
	return &Plugin[U]{directory: defaultDirectory}
}

// Disk keeps the pictures on the disk named name, a private one that signs
// URLs, in place of the application's default disk. The application doesn't
// start with another.
func (p *Plugin[U]) Disk(name string) *Plugin[U] {
	p.disk = name

	return p
}

// Directory keeps the pictures in the directory path of the disk, in place
// of signatures.
func (p *Plugin[U]) Directory(path string) *Plugin[U] {
	p.directory = strings.Trim(path, "/")

	return p
}

// Owner deletes the signatures of a deleted M with it, in the delete's
// transaction, and their pictures once it commits. Name each model that is
// signed. A record in the trash keeps its signatures, and a delete of a query
// bypasses this, as it does every model event.
func (p *Plugin[U]) Owner[M any]() *Plugin[U] {
	p.owners = append(p.owners, laravel.ListenAtDispatch(func(ctx context.Context, deleted model.Deleted[M]) error {
		held, err := signaturesOf(&deleted.Model).Get(ctx)
		if err != nil {
			return err
		}
		for i := range held {
			if err := remove(ctx, &held[i]); err != nil {
				return err
			}
		}
		return nil
	}))

	return p
}

// ID returns the plugin's ID, unique among a panel's plugins.
func (*Plugin[U]) ID() string { return "signature" }

// Schema returns the version of the schema that the bundle in dist was
// built for, which its asset module lists too.
func (*Plugin[U]) Schema() int { return 1 }

// Install registers the plugin's translations, where the pictures go and the
// owners' cleanup, once for the application, with the first panel's plugin.
func (p *Plugin[U]) Install(app *laravel.Registrar) error {
	app.Translations(translations)
	app.Services(&pictures{disk: cmp.Or(p.disk, app.Config().Filesystems.Default), directory: p.directory})
	app.Listeners(p.owners...)

	return nil
}

// Register adds the elements' module to panel, and the addresses of the
// pictures' disk to its Content Security Policy.
func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
	panel.AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "signature-panel", bundle, "signature.js").
		Components(padComponent, entryComponent).
		Stylesheets("signature.css").
		Schema(1))
	panel.ContentSecurityPolicyDisk(p.disk)
}

// Boot refuses a disk that anybody reads, and one that signs no URLs, which
// the panel couldn't show a picture of.
func (p *Plugin[U]) Boot(app *laravel.Registrar, _ halogen.PanelInfo) error {
	disks := app.Config().Filesystems
	name := cmp.Or(p.disk, disks.Default)
	if problem := diskProblem(disks, name, 0); problem != "" {
		return fmt.Errorf("the signatures are kept on a private disk that signs URLs, and %s: name another with Disk", problem)
	}

	return nil
}

// An S3 bucket's policy, out of the plugin's sight, decides who reads its
// files, whether it has a URL or not.
func diskProblem(disks config.Filesystems, name string, depth int) string {
	disk, ok := disks.Disks[name]
	if !ok {
		return "the application has no disk named " + strconv.Quote(name)
	}
	open := "anybody reads the files of the disk " + strconv.Quote(name)
	switch disk := disk.(type) {
	case config.LocalDisk:
		if disk.Public {
			return open
		}
		if disk.Mount == "" {
			return "the disk " + strconv.Quote(name) + " signs no URLs without a Mount"
		}
	case config.CloudDisk:
		if disk.URL != "" {
			return open
		}
	case config.ReadThroughDisk:
		if depth > len(disks.Disks) {
			return "the disk " + strconv.Quote(name) + " reads through itself"
		}
		return cmp.Or(diskProblem(disks, disk.Primary, depth+1), diskProblem(disks, disk.Fallback, depth+1))
	}

	return ""
}

// CheckUser is the user whom the plugin directory's check signs in.
type CheckUser struct{ ID int64 }

// AuthIdentifier returns the user's ID.
func (u CheckUser) AuthIdentifier() string { return strconv.FormatInt(u.ID, 10) }

// AuthPassword returns no password.
func (CheckUser) AuthPassword() string { return "" }

// AuthRememberToken returns no token.
func (CheckUser) AuthRememberToken() string { return "" }
