package halogen

import (
	"cmp"
	"context"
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
// call, since the application serves its files. An empty name is the
// application's default disk. Each call adds a disk. One that the
// configuration lacks is logged as a warning, since the environment decides
// which disks there are: s3 needs its AWS_BUCKET.
func (p *Panel[U]) ContentSecurityPolicyDisk(disk string) *Panel[U] {
	p.engine.csp.disks = append(p.engine.csp.disks, disk)

	return p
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
		name := cmp.Or(queue[0], filesystems.Default)
		if slices.Contains(seen, name) {
			continue
		}
		seen = append(seen, name)
		disk, ok := filesystems.Disks[name]
		if !ok {
			slog.Warn("halogen: the panel's Content Security Policy allows no address of a disk that the configuration doesn't have", "disk", name)
			continue
		}
		if through, ok := disk.(config.ReadThroughDisk); ok {
			queue = append(queue, through.Primary, through.Fallback)
			continue
		}
		public, signed, err := bucketURLs(disk)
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
// link is signed with keys of no account, since only its address counts. Only a bucket without a region asks the network,
// for the region of the machine.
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
	built, err := storage.New(config.Filesystems{Default: "bucket", Disks: map[string]config.Disk{"bucket": disk}}, "", slog.Default(), nil)
	if err != nil {
		return public, "", err
	}
	signed, err = built.TemporaryURL(context.Background(), "file", time.Minute)

	return public, signed, err
}
