#!/usr/bin/env bash
# Run in the application of follow.sh: generates a User resource, compiles the other generators' output beside it and
# tests both. The tests in go/console compile themes, icon sets and tenant pages.
set -euo pipefail

# One build runs the rest.
go run . make:halogen-resource User --generate </dev/null
sed -i 's|Resources(Products())|Resources(Products(), Users())|' admin/panel.go
grep 'Resources(Products(), Users())' admin/panel.go
go mod tidy
go build -o "$RUNNER_TEMP/my-app" .
while read -r command; do
  # shellcheck disable=SC2086
  "$RUNNER_TEMP/my-app" $command </dev/null
done <<'COMMANDS'
halogen:install --notifications --saved-views --activity-log --discussions --collaboration --imports --ai --assistant
make:halogen-exporter User --generate --xlsx
make:halogen-importer User
make:halogen-action Welcome --model User
make:halogen-widget SalesOverview
make:halogen-widget SalesChart --chart
make:halogen-widget UsersOverview --model User
make:halogen-widget UsersChart --chart --model User
make:halogen-widget RecentUsers --table --model User
make:halogen-page Reports
make:halogen-page Newsletter --form
make:halogen-page Usage --read-only
make:halogen-cluster Website
make:halogen-component MapPicker
make:halogen-plugin Notices --element
make:halogen-panel Write --renderer halogenhq.dev/halogen/react
COMMANDS

# The policy that a model's action calls, which the application writes.
mkdir policies
cat >policies/user.go <<'GO'
package policies

import (
	"context"

	"go.laravel.com/auth"

	"app/models"
)

func UpdateUser(*models.User) auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}
GO

# What the commands print to add, for the tests that they write.
sed -i \
  -e 's|^\t"halogenhq.dev/halogen/form"$|\t"halogenhq.dev/halogen/action"\n&|' \
  -e 's|^\t\tRecordTitleAttribute(.*$|&\n\t\tExport(UserExport).\n\t\tImport(UserImport).\n\t\tRecordActions(action.NewRecordAction(Welcome{})).|' \
  admin/users.go
grep 'NewRecordAction(Welcome{})' admin/users.go
sed -i 's|^\t\tResources(Products(), Users())$|&.\n\t\tPages(ReportsPage(), NewsletterPage(), UsagePage())|' admin/panel.go
grep 'Pages(ReportsPage()' admin/panel.go
for file in database/migrations/2*.go; do
  if grep -qF "$(basename "$file" .go)" database/migrations/migrations.go; then continue; fi
  run=$(sed -n 's/^func \([A-Za-z]*\)(.*/\1/p' "$file")
  sed -i "s|^}\$|\t{Name: \"$(basename "$file" .go)\", Run: $run},\n&|" database/migrations/migrations.go
done

# The first run writes the resource's schema for review. The second checks it.
go mod tidy
go run . migrate
go vet ./...
go test ./... || test -s admin/testdata/snapshots/users.user.json
go test ./...
