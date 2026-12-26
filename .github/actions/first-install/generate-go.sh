#!/usr/bin/env bash
# Run in the application of follow.sh: generates a User resource, compiles the other generators' output beside it and
# tests both. The tests in go/console compile themes, icon sets and tenant pages.
set -euo pipefail

# One build runs the rest.
go run . make:halogen-resource User --generate </dev/null
grep 'Resources(Products(), Users())' admin/panel.go
# The tests of the resource need a policy that lets them in.
sed -i 's/return auth\.Deny("Nobody may .* yet\.")/return nil/' policies/user.go
sed -i '/^\tt\.Skip(/d' admin/users_test.go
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
make:halogen-dashboard Sales
make:halogen-dashboard Home --home
make:halogen-page Reports
make:halogen-page Newsletter --form
make:halogen-page Usage --read-only
make:halogen-cluster Website
make:halogen-component MapPicker
make:halogen-plugin Notices --element
make:halogen-panel Write --renderer react
COMMANDS

# What the commands print to add, for the tests that they write.
sed -i \
  -e 's|^\t"halogenhq.dev/halogen/form"$|\t"halogenhq.dev/halogen/action"\n&|' \
  -e 's|^\t\tRecordTitleAttribute(.*$|&\n\t\tExport(UserExport).\n\t\tImport(UserImport).\n\t\tRecordActions(action.NewRecordAction(Welcome{})).|' \
  admin/users.go
grep 'NewRecordAction(Welcome{})' admin/users.go
sed -i 's|^\t\tResources(Products(), Users())|\t\tPages(ReportsPage(), NewsletterPage(), UsagePage()).\n&|' admin/panel.go
grep 'Pages(ReportsPage()' admin/panel.go

# The first run writes the resource's schema for review. The second checks it.
go mod tidy
go run . migrate
go vet ./...
go test ./... || test -s admin/testdata/snapshots/users.user.json
go test ./...
