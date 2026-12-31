#!/usr/bin/env bash
# Follows the "Installation" and "Quickstart" pages in a new application, as a reader does: it runs their commands in
# order, React's where each renderer has its own, and, after some of them, makes the edits that the page's text asks
# for. PAGES is the directory of APP_LANGUAGE's docs, as scripts/docs.mjs writes them. HALOGEN is a checkout to
# install in place of the release that the page names, or empty. UPGRADE is a checkout to move the application to at the
# end, or empty. GO_COMMIT is the commit of either that Go takes from halogenhq.dev, or empty.

# shellcheck disable=SC2094 # `sample` reads a page, whatever file it is asked for.
set -euo pipefail

url=http://localhost:${PORT:-8000}
password='correct horse 7 battery'
serve=(laravel dev)
if [ "$APP_LANGUAGE" = php ]; then
  serve=(php artisan serve --host localhost --port "${PORT:-8000}")
fi
scratch=$(mktemp -d)
server=

finish() {
  local status=$?
  stop
  if [ "$status" != 0 ] && [ -f "$scratch/server.log" ]; then
    echo "::group::The log of ${serve[*]}"
    cat "$scratch/server.log"
    echo '::endgroup::'
  fi
}
trap finish EXIT

fail() {
  echo "::error::$*"
  exit 1
}

page() {
  awk '/^## / { removing = $0 == "## Removing Halogen" } !removing' "$PAGES/$1.md"
}

# The first sample whose title has `$1`, of the quickstart or of page `$2`.
sample() {
  page "${2:-getting-started/quickstart}" | awk -v title="$1" '
    /^```/ { if (found) done = 1; found = !done && index($0, "title=\"") && index($0, title); next }
    found { print; any = 1 }
    END { exit !any }'
}

# A sample with the first lines that the page leaves to the reader, in the namespace `$2` if it has one.
php_sample() {
  printf '<?php\n\n'
  if [ -n "${2:-}" ]; then printf 'namespace %s;\n\n' "$2"; fi
  sample "$1"
}

# Replaces with sed and fails when the file then lacks `$1`, which an edit that matched nothing leaves out.
edit() {
  local expected=$1 file=${*: -1}
  sed "${@:2:$#-2}" "$file" > "$scratch/edited"
  cat "$scratch/edited" > "$file"
  grep -qF -- "$expected" "$file" || fail "$file has no place for $expected."
}

visit() {
  curl -sS -b "$scratch/cookies" -c "$scratch/cookies" -H 'Sec-Fetch-Site: same-origin' "$@"
}

start() {
  # A process group of its own, which `stop` ends whole.
  set -m
  LARAVEL_BYPASS_ENV_CHECK=1 "${serve[@]}" </dev/null >"$scratch/server.log" 2>&1 &
  server=$!
  set +m
  for _ in {1..300}; do
    kill -0 "$server" 2>/dev/null || fail "${serve[*]} stopped."
    if curl -fs -o /dev/null "$url/admin/login"; then return; fi
    sleep 2
  done
  fail "$url/admin/login doesn't answer."
}

stop() {
  if [ -n "$server" ]; then
    kill -- "-$server" 2>/dev/null || true
    wait "$server" 2>/dev/null || true
    # A watcher left in the group starts the application again at the next edit, in place of the next server.
    for _ in {1..30}; do
      kill -0 -- "-$server" 2>/dev/null || break
      sleep 1
    done
    kill -KILL -- "-$server" 2>/dev/null || true
    # The application may outlive the group too.
    fuser --silent --kill -TERM "${PORT:-8000}/tcp" || true
    for _ in {1..30}; do
      curl -s -o /dev/null "$url" || break
      sleep 1
    done
    server=
  fi
}

sign_in() {
  visit -f -o /dev/null "$url/admin/login"
  jq -n --arg email "$email" --arg password "$password" '{$email, $password}' > "$scratch/login.json"
  visit -f -o /dev/null --json "@$scratch/login.json" "$url/admin/login"
  visit -fL -o "$scratch/panel.html" "$url/admin"
  grep -qF "$name" "$scratch/panel.html" || fail "The panel doesn't greet $name."
}

create_a_product() {
  local status
  status=$(visit -o "$scratch/refused.json" -w '%{http_code}' --json '{"name": "Desk Lamp", "sku": "LAMP-01", "stock": 5}' "$url/admin/products")
  if [ "$status" != 422 ] || ! jq -e '.errors | keys == ["price"]' "$scratch/refused.json" >/dev/null; then
    fail "A product without a price answers $status: $(cat "$scratch/refused.json")"
  fi
  visit -f -o /dev/null --json '{"name": "Desk Lamp", "sku": "LAMP-01", "price": "25", "stock": 5}' "$url/admin/products"
  visit -fL -o "$scratch/products.html" "$url/admin/products"
  grep -F 'Desk Lamp' "$scratch/products.html" | grep -qF '25.00' || fail "The list doesn't hold the lamp and its price."
}

# What the text of page `$1` asks for once command `$2` has run.
after() {
  case "$APP_LANGUAGE $1: $2" in
    'rust installation: cargo add halogen@'*)
      edit HalogenServiceProvider 's/^    Application::configure()$/&\
        .with_providers(|providers| {\
            providers.add(halogen::HalogenServiceProvider::<halogen_react::React>::new());\
        })/' src/app.rs
      ;;
    'rust installation: laravel halogen:install --notifications --saved-views')
      edit SavedView 's/\.renderer::<halogen_react::React>()$/&\
        .database_notifications::<crate::models::DatabaseNotification>()\
        .saved_views::<crate::models::SavedView>()/' src/admin/mod.rs
      ;;
    'rust quickstart: laravel make:migration '*)
      sample create_products_table.rs > "$(ls database/migrations/*_create_products_table.rs)"
      ;;
    'rust quickstart: laravel migrate')
      sample src/models/product.rs > src/models/product.rs
      printf 'mod product;\npub use product::{Product, ProductFactory};\n' >> src/models/mod.rs
      ;;
    'rust quickstart: laravel make:halogen-resource '*)
      # The page answers "Everyone who may open the panel" to the command, which nobody does here.
      sed -i 's/^        false$/        true/' src/policies/product.rs
      # A release up to 0.9 writes the test directly in `tests/`.
      grep -rl '^#\[ignore = ' tests | xargs sed -i '/^#\[ignore = /d'
      ;;
    'go installation: go get halogenhq.dev/halogen@'*)
      edit console.New \
        -e 's|^	"app/commands"$|	"halogenhq.dev/halogen/console"\
\
&|' \
        -e 's|^		Commands: *commands.All,$|		Packages: []laravel.Package{console.New[models.User]()},\
&|' bootstrap/app.go
      ;;
    'go installation: laravel halogen:install --renderer '*)
      # The latest release may print the line in place of adding it.
      grep -qF 'admin.Panel()' bootstrap/app.go || edit 'admin.Panel()' \
        -e 's|^	"app/commands"$|	"app/admin"\
&|' \
        -e 's|console.New\[models.User\]()|&, admin.Panel()|' bootstrap/app.go
      go mod tidy
      ;;
    'go installation: laravel halogen:install --notifications --saved-views')
      edit SavedViews 's|^		Renderer(react.New())$|&.\
		DatabaseNotifications(Notifications).\
		SavedViews(SavedViews)|' admin/panel.go
      for file in database/migrations/2*.go; do
        if grep -qF "$(basename "$file" .go)" database/migrations/migrations.go; then continue; fi
        run=$(sed -n 's/^func \([A-Za-z]*\)(.*/\1/p' "$file")
        edit "$run" "s|^}\$|	{Name: \"$(basename "$file" .go)\", Run: $run},\\
&|" database/migrations/migrations.go
      done
      ;;
    'go quickstart: laravel make:migration '*)
      { printf 'package migrations\n\n' && sample create_products_table.go; } > "$(ls database/migrations/*_create_products_table.go)"
      ;;
    'go quickstart: laravel migrate')
      { printf 'package models\n\n' && sample models/product.go; } > models/product.go
      {
        printf 'package factories\n\nimport (\n\t"strings"\n\n\t"go.laravel.com/factory"\n\n\t"app/models"\n)\n'
        sample database/factories/product.go
      } > database/factories/product.go
      ;;
    'go quickstart: laravel make:halogen-resource '*)
      grep -qF 'Resources(Products())' admin/panel.go || edit 'Resources(Products())' 's|^		SavedViews(SavedViews)$|&.\
		Resources(Products())|' admin/panel.go
      # The page answers "Everyone who may open the panel" to the command, which nobody does here.
      sed -i 's/return auth\.Deny("Nobody may .* yet\.")/return nil/' policies/product.go
      sed -i '/^	t\.Skip(/d' admin/products_test.go
      ;;
    'php installation: php artisan halogen:install '*' --notifications --saved-views')
      edit savedViews "s/^            ->accessFor('open-admin')\$/&\\
            ->databaseNotifications()\\
            ->savedViews()/" app/Providers/AdminPanelProvider.php
      ;;
    'php quickstart: php artisan make:model '*)
      php_sample create_products_table.php > "$(ls database/migrations/*_create_products_table.php)"
      ;;
    'php quickstart: php artisan migrate')
      php_sample app/Models/Product.php 'App\Models' > app/Models/Product.php
      php_sample database/factories/ProductFactory.php 'Database\Factories' > database/factories/ProductFactory.php
      ;;
    'php quickstart: php artisan make:halogen-resource '*)
      php_sample app/Policies/ProductPolicy.php 'App\Policies' > app/Policies/ProductPolicy.php
      # A panel that finds its resources needs no line of its own.
      grep -qF -- '->discover(' app/Providers/AdminPanelProvider.php || edit ProductResource::class \
        's|^                //$|                \\App\\Admin\\ProductResource::class,|' app/Providers/AdminPanelProvider.php
      # A release up to 0.8 writes a second test, whose first run fails, and its page doesn't run this file.
      grep -qF assertSchemaSnapshot tests/Feature/Admin/ProductResourceTest.php ||
        sed -i '/markTestSkipped(/d' tests/Feature/Admin/ProductResourceTest.php
      ;;
    'php quickstart: php artisan make:test '*)
      php_sample tests/Feature/ProductResourceTest.php > tests/Feature/ProductResourceTest.php
      ;;
  esac
}

# Requires the Halogen of the checkout `$1`.
require_checkout() {
  case "$APP_LANGUAGE" in
    rust)
      cargo add halogen --path "$1/rust/halogen"
      cargo add halogen-react --path "$1/rust/halogen-react"
      ;;
    go)
      if [ -n "${GO_COMMIT:-}" ]; then
        go get "halogenhq.dev/halogen@$GO_COMMIT"
      else
        go mod edit -replace "halogenhq.dev/halogen=$1/go"
        go get halogenhq.dev/halogen
      fi
      ;;
    php)
      composer config repositories.halogen --json \
        "$(jq -n --arg url "$1/php" '{type: "path", $url, options: {reference: "none", versions: {"halogen/halogen": "dev-main"}}}')"
      composer require halogen/halogen:dev-main
      ;;
  esac
}

follow() {
  local commands written command
  mapfile -t commands < <(page "getting-started/$1" | awk '/^```/ { shell = $0 == "```sh" || /^```sh tab="React"/; next } shell')
  [ "${#commands[@]}" != 0 ] || fail "$1 has no commands."
  if [ "$1" = installation ] && [[ "${commands[*]}" != *'git clone '* ]]; then
    if [ "$APP_LANGUAGE" = php ]; then
      laravel new my-app --php --database sqlite --no-node </dev/null
    else
      laravel new my-app "--$APP_LANGUAGE" </dev/null
    fi
    cd my-app
    if [ -n "$UPGRADE" ]; then prepare_upgrade; fi
  fi
  for written in "${commands[@]}"; do
    command=$written
    echo "::group::$written"
    case "$written" in
      'cargo add halogen@'* | 'go get halogenhq.dev/halogen@'* | 'composer require halogen/halogen')
        if [ -n "$HALOGEN" ]; then command="require_checkout '$HALOGEN'"; fi
        ;;
      'laravel make:halogen-user '* | 'php artisan make:halogen-user '*)
        [[ "$written" =~ --name[\ =]\"([^\"]+)\"\ --email[\ =]([^ ]+) ]] || fail "No name and email in: $written"
        name=${BASH_REMATCH[1]} email=${BASH_REMATCH[2]}
        command+=" --password '$password'"
        ;;
      'laravel dev' | 'php artisan serve')
        command='start && sign_in'
        ;;
      'cargo test '* | 'go test '*)
        # In a release up to 0.8 the first run writes a snapshot and fails, as its page says.
        if page getting-started/quickstart | grep -qF 'The first run writes the snapshot'; then command="$written || $written"; fi
        ;;
    esac
    eval "$command" </dev/null
    after "$1" "$written"
    echo '::endgroup::'
  done
}

if [ -n "$UPGRADE" ]; then
  # shellcheck source=.github/actions/first-install/upgrade.sh
  source "$(dirname "$0")/upgrade.sh"
fi
follow installation
stop
follow quickstart
start
sign_in
create_a_product
if [ -n "$UPGRADE" ]; then upgrade; fi
