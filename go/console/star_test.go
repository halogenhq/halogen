package console

import (
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/console"
	"go.laravel.com/laraveltest"
	"go.laravel.com/process"
	"go.laravel.com/processtest"
)

const starredCheck = "gh api user/starred/halogenhq/halogen"

func TestStarAsksASignedInUserWhoHasntStarredTheRepository(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	processes := processtest.New(client).
		Respond("gh auth status", processtest.Result{}).
		Respond(starredCheck, processtest.Result{ExitCode: 1}).
		PreventStrayProcesses()

	if !shouldAskStar(client.Context(), filepath.Join(t.TempDir(), "declined-stars")) {
		t.Fatal("a signed-in user who hasn't starred the repository isn't asked")
	}
	processes.AssertRanInOrder("gh auth status", starredCheck)
	processes.AssertRanWhere(func(cmd *process.Command) bool {
		return cmd.Timeout == 5*time.Second && cmd.Env["GH_PROMPT_DISABLED"] == "1"
	})
}

func TestStarSkipsARepositoryAlreadyStarred(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	processtest.New(client)

	if shouldAskStar(client.Context(), filepath.Join(t.TempDir(), "declined-stars")) {
		t.Fatal("a user who starred the repository is asked again")
	}
}

func TestStarSkipsWhenGhIsMissingSignedOutOrSlow(t *testing.T) {
	for name, answer := range map[string]processtest.Answer{
		"missing":    processtest.FailedToStart(exec.ErrNotFound),
		"signed out": processtest.Result{ExitCode: 1},
		"slow":       processtest.TimedOut(processtest.Result{}),
	} {
		t.Run(name, func(t *testing.T) {
			client := laraveltest.New(t, laravel.Options{})
			processes := processtest.New(client).Respond("gh auth status", answer)

			if shouldAskStar(client.Context(), filepath.Join(t.TempDir(), "declined-stars")) {
				t.Fatal("the user is asked without a working gh")
			}
			processes.AssertNotRan(starredCheck)
		})
	}
}

func TestStarDefaultAnswerDeclines(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	processes := processtest.New(client).
		Respond("gh auth status", processtest.Result{}).
		Respond(starredCheck, processtest.Result{ExitCode: 1}).
		PreventStrayProcesses()
	home := t.TempDir()
	t.Setenv("HOME", home)

	offerStar(client.Context(), console.New(strings.NewReader("\n"), io.Discard, io.Discard))

	processes.AssertRanInOrder("gh auth status", starredCheck)
	if data, err := os.ReadFile(filepath.Join(home, ".halogen", "declined-stars")); err != nil || string(data) != "halogenhq/halogen\n" {
		t.Fatalf("declined-stars holds %q, %v", data, err)
	}
}

func TestStarDeclineIsKeptBesideOtherRepositories(t *testing.T) {
	declined := filepath.Join(t.TempDir(), ".halogen", "declined-stars")

	declineStar(declined)
	if data, err := os.ReadFile(declined); err != nil || string(data) != "halogenhq/halogen\n" {
		t.Fatalf("declined-stars holds %q, %v", data, err)
	}

	if err := os.WriteFile(declined, []byte("laravel/go\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	declineStar(declined)
	if data, err := os.ReadFile(declined); err != nil || string(data) != "laravel/go\nhalogenhq/halogen\n" {
		t.Fatalf("declined-stars holds %q, %v", data, err)
	}
}

func TestStarDeclinedIsNotAskedAgain(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	processes := processtest.New(client)
	declined := filepath.Join(t.TempDir(), "declined-stars")
	if err := os.WriteFile(declined, []byte("laravel/go\nhalogenhq/halogen\n"), 0o600); err != nil {
		t.Fatal(err)
	}

	if shouldAskStar(client.Context(), declined) {
		t.Fatal("a declined repository is asked again")
	}
	processes.AssertNothingRan()
}

func TestStarPutsTheRepositoryThroughGh(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	processes := processtest.New(client)

	if !star(client.Context()) {
		t.Fatal("a successful gh doesn't star")
	}
	processes.AssertRan("gh api --method PUT user/starred/halogenhq/halogen")
}
