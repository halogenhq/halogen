package console

import (
	"context"
	"flag"
	"fmt"
	"go/token"
	"os"
	"path/filepath"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/str"
)

// makeClusterCommand writes a cluster shared by the pages and resources of a panel.
type makeClusterCommand struct {
	dir   string
	force bool
}

// Name returns the command's name.
func (*makeClusterCommand) Name() string { return "make:halogen-cluster" }

// Description returns the command's summary.
func (*makeClusterCommand) Description() string { return "Create a cluster for resources and pages" }

// Arguments declares the cluster's name.
func (*makeClusterCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "NAME", Description: "The cluster, such as Website or WebsiteCluster", Required: true}}
}

// Flags declares the panel directory and replacement option.
func (m *makeClusterCommand) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&m.force, "force", false, "Replace the existing cluster file")
	flags.BoolVar(&m.force, "F", false, "Replace the existing cluster file")
	flags.StringVar(&m.dir, "dir", panelDir, "The panel's package directory")
}

// Run writes the cluster and shows how to join it.
func (m *makeClusterCommand) Run(ctx context.Context, c *console.Console) error {
	name := str.Studly(c.Args[0])
	if name != "Cluster" {
		name = strings.TrimSuffix(name, "Cluster")
	}
	if !token.IsExported(name) || !token.IsIdentifier(name) {
		return console.Usagef("%q isn't an exported Go name, such as Website", c.Args[0])
	}
	if !token.IsIdentifier(m.dir) || token.IsKeyword(m.dir) || m.dir == "_" {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", m.dir)
	}
	file := filepath.Join(m.dir, str.Snake(name)+"_cluster.go")
	data := map[string]string{"Package": m.dir, "Name": name + "Cluster", "Title": str.Headline(name), "Slug": str.Kebab(name)}
	base := config.From(ctx).App.BasePath
	source, err := render(base, "cluster.go.stub", data)
	if err != nil {
		return err
	}
	path := filepath.Join(base, file)
	err = create(path, source)
	if exists(err) {
		if !m.force {
			return fmt.Errorf("`%s` is there already: %w", filepath.ToSlash(file), err)
		}
		err = os.WriteFile(path, source, 0o644)
	}
	if err != nil {
		return err
	}
	c.Successf("Cluster created at `%s`.", filepath.ToSlash(file))
	c.Infof("Join it with `.Cluster(%sCluster)` on a resource, page or dashboard.", name)
	return nil
}
