package halogen

import (
	"context"
	"fmt"
	"log/slog"
	"net/url"
	"slices"
	"sync"
	"time"

	"go.laravel.com/config"
	"go.laravel.com/storage"
)

// ContentSecurityPolicyDisk allows the addresses that serve the files of the
// disk named disk to the panel's images, audio and video: its public URL's
// and, for a private bucket, the one that signs its temporary URLs:
//
//	panel.ContentSecurityPolicyDisk("media")
//
// A read-through disk allows those of both its disks. A local disk needs no
// call, since the application serves its files. Each call adds a disk. The
// panel fails to boot when the configuration has no disk of that name.
func (p *Panel[U]) ContentSecurityPolicyDisk(disk string) *Panel[U] {
	p.engine.csp.disks = append(p.engine.csp.disks, disk)

	return p
}

func (p *panel) policyDiskProblems(filesystems config.Filesystems) []error {
	var problems []error
	for _, name := range p.csp.disks {
		if _, ok := filesystems.Disks[name]; !ok {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's ContentSecurityPolicyDisk is %s, which the configuration's Filesystems.Disks doesn't have: add the disk, or name another", p.id, name))
		}
	}

	return problems
}

// The sources are read at the first response, so that a command looks no bucket's region up.
func (c *contentSecurityPolicy) withDisks(filesystems config.Filesystems) func() map[string][]string {
	return sync.OnceValue(func() map[string][]string {
		origins := diskOrigins(filesystems, c.disks)
		if len(origins) == 0 {
			return c.sources
		}
		allowed := c.clone()
		allowed.add(DirectiveImgSrc, origins...)
		allowed.add(DirectiveMediaSrc, origins...)

		return allowed.sources
	})
}

func diskOrigins(filesystems config.Filesystems, disks []string) []string {
	var origins, seen []string
	for queue := slices.Clone(disks); len(queue) > 0; queue = queue[1:] {
		name := queue[0]
		if slices.Contains(seen, name) {
			continue
		}
		seen = append(seen, name)
		if through, ok := filesystems.Disks[name].(config.ReadThroughDisk); ok {
			queue = append(queue, through.Primary, through.Fallback)
			continue
		}
		public, signed, err := bucketURLs(filesystems.Disks[name])
		if err != nil {
			slog.Warn("halogen: the panel's Content Security Policy can't tell the address of the disk's signed URLs", "disk", name, "error", err)
		}
		for _, link := range []string{public, signed} {
			if at, err := url.Parse(link); err == nil && at.Host != "" && !slices.Contains(origins, at.Scheme+"://"+at.Host) {
				origins = append(origins, at.Scheme+"://"+at.Host)
			}
		}
	}

	return origins
}

// The public URL of a bucket and one that it signs, or neither for a local disk, whose files the application serves. The
// link is signed on the machine, with keys of no account, since only its address counts.
func bucketURLs(disk config.Disk) (public, signed string, err error) {
	keys := config.AWSCredentials{AccessKeyID: "halogen", SecretAccessKey: "halogen"}
	switch bucket := disk.(type) {
	case config.S3Disk:
		public, bucket.Credentials = bucket.URL, keys
		disk = bucket
	case config.CloudDisk:
		public, bucket.Credentials = bucket.URL, keys
		disk = bucket
	default:
		return "", "", nil
	}
	built, err := storage.New(config.Filesystems{Default: "bucket", Disks: map[string]config.Disk{"bucket": disk}}, "", slog.Default())
	if err != nil {
		return public, "", err
	}
	signed, err = built.TemporaryURL(context.Background(), "file", time.Minute)

	return public, signed, err
}
