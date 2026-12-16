//go:build halogen_dev_mcp

package console

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
)

// The agent reads the standard output as the protocol's messages, so a log line there would break it.
func TestTheDevelopmentServerRefusesALogOnTheStandardOutput(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{New[operator]()}}, laraveltest.Env(map[string]string{"LOG_CHANNEL": "stdout"}))

	client.Command("halogen:mcp").AssertFailed().AssertErrorOutputContains("start it with `LOG_CHANNEL=stderr`")
}
