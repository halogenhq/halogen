package halogen

import (
	"context"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/config"

	"halogenhq.dev/halogen/internal/csp"
)

func policyDisks() config.Filesystems {
	return config.Filesystems{Default: "local", Disks: map[string]config.Disk{
		"local":  config.LocalDisk{Root: "storage/app/private", Mount: "/storage/private/local"},
		"media":  config.S3Disk{Bucket: "forge-media", Region: "eu-west-1", URL: "https://media.example.com/files"},
		"drafts": config.S3Disk{Bucket: "forge-drafts", Region: "eu-west-1"},
		"minio":  config.S3Disk{Bucket: "forge", Region: "eu-west-1", Endpoint: "http://localhost:9000", PathStyle: true},
		"cloud":  config.CloudDisk{Bucket: "forge", Endpoint: "https://account.r2.example.com"},
		"moving": config.ReadThroughDisk{Primary: "drafts", Fallback: "cloud"},
		"itself": config.ReadThroughDisk{Primary: "itself", Fallback: "local"},
		"unset":  config.S3Disk{URL: "https://unset.example.com"},
	}}
}

func TestADiskAllowsItsPublicAndItsSignedAddress(t *testing.T) {
	for disk, want := range map[string][]string{
		"local":  nil,
		"media":  {"https://media.example.com", "https://forge-media.s3.eu-west-1.amazonaws.com"},
		"drafts": {"https://forge-drafts.s3.eu-west-1.amazonaws.com"},
		"minio":  {"http://localhost:9000"},
		"cloud":  {"https://account.r2.example.com"},
		"moving": {"https://forge-drafts.s3.eu-west-1.amazonaws.com", "https://account.r2.example.com"},
		"itself": nil,
		"unset":  {"https://unset.example.com"},
	} {
		if got := diskOrigins(policyDisks(), []string{disk}); !slices.Equal(got, want) {
			t.Errorf("the %s disk allows %v, want %v", disk, got, want)
		}
	}
}

func TestAPanelsDisksJoinItsImagesAndItsMedia(t *testing.T) {
	panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }).
		ContentSecurityPolicy(DirectiveImgSrc, "https://cdn.example.com").
		ContentSecurityPolicyDisk("drafts").
		ContentSecurityPolicyDisk("cloud").
		ContentSecurityPolicyDisk("drafts")
	if problems := panel.engine.policyDiskProblems(policyDisks()); len(problems) > 0 {
		t.Fatalf("the configuration's disks fail the boot: %v", problems)
	}

	policy := csp.Header(panel.engine.csp.withDisks(policyDisks())(), "abc", "")
	for _, want := range []string{
		"img-src 'self' data: blob: https://cdn.example.com https://forge-drafts.s3.eu-west-1.amazonaws.com https://account.r2.example.com;",
		"media-src 'self' https://forge-drafts.s3.eu-west-1.amazonaws.com https://account.r2.example.com;",
	} {
		if !strings.Contains(policy, want) {
			t.Errorf("the policy doesn't hold %q:\n%s", want, policy)
		}
	}

	problems := panel.ContentSecurityPolicyDisk("archive").engine.policyDiskProblems(policyDisks())
	if len(problems) != 1 || !strings.Contains(problems[0].Error(), "the admin panel's ContentSecurityPolicyDisk is archive") {
		t.Errorf("the problems are %v", problems)
	}
}
