# shellcheck shell=bash
# Part of follow.sh. It turns on what else keeps tables in the application that follow.sh made on the released Halogen,
# moves it to the checkout UPGRADE by the checkout's upgrade guide, and compares its tables with those of a new install.
# shellcheck disable=SC2154 # `scratch` and `url` are follow.sh's.

database=${DATABASE_URL:?}

artisan() {
  if [ "$APP_LANGUAGE" = php ]; then php artisan "$@"; else laravel "$@"; fi </dev/null
}

# PostgreSQL in every language, so that one query compares the tables.
prepare_upgrade() {
  cp -R database/migrations "$scratch/migrations"
  if [ "$APP_LANGUAGE" = php ]; then
    edit DB_URL "s|^DB_CONNECTION=.*|DB_CONNECTION=pgsql\\
DB_URL=$database|" .env
  fi
}

install_features() {
  local flags=(--notifications --saved-views --activity-log --discussions --collaboration --ai --assistant)
  if [ "$APP_LANGUAGE" != php ]; then flags+=(--imports); fi
  artisan halogen:install "${flags[@]}"
}

turn_on_features() {
  case "$APP_LANGUAGE" in
    rust)
      edit DiscussionMessage 's/\.saved_views::<crate::models::SavedView>()/&\
        .activity_log::<crate::models::ActivityEntry>()\
        .discussions::<crate::models::DiscussionMessage>()\
        .collaboration_drafts::<crate::models::CollaborationDraft>()/' src/admin/mod.rs
      ;;
    go)
      edit 'Discussions(Discussions)' \
        's/SavedViews(SavedViews)/&.ActivityLog(ActivityLog).Discussions(Discussions).CollaborationDrafts(CollaborationDrafts)/' \
        admin/panel.go
      go mod tidy
      ;;
    php)
      edit 'discussions()' 's/->savedViews()/&->activityLog()->discussions()->collaborationDrafts()/' app/Providers/AdminPanelProvider.php
      ;;
  esac
}

minor() {
  jq -r '.version | split(".")[:2] | join("-")' "$1/packages/core/package.json"
}

# The steps of the guide that this application needs. A patch has no guide, and a minor has one once something asks for it.
follow_guide() {
  local guide name file
  guide=prologue/upgrade/$(minor "$UPGRADE")
  PAGES=$UPGRADE/${PAGES#*/released/}
  if [ "$(minor "$UPGRADE/released")" = "$(minor "$UPGRADE")" ] || [ ! -f "$PAGES/$guide.md" ]; then return; fi
  page "$guide" >"$scratch/guide.md"
  case "$APP_LANGUAGE $guide" in
    'rust prologue/upgrade/0-9')
      sed -nE '/^pub (mentions|answer)/p' "$scratch/guide.md" >"$scratch/fields"
      edit answer_read -e "/pub mentions: /{r $scratch/fields" -e 'd;}' src/models/discussion_message.rs
      ;;
  esac
  while read -r name; do
    artisan make:migration "$name"
    file=$(ls database/migrations/*_"$name".*)
    case "$APP_LANGUAGE" in
      go) printf 'package migrations\n\n' ;;
      php) printf '<?php\n\n' ;;
    esac >"$file"
    sample "$name" "$guide" >>"$file"
  done < <(sed -nE 's/^(laravel|php artisan) make:migration ([a-z0-9_]+)$/\2/p' "$scratch/guide.md")
}

tables() {
  psql "$1" --quiet --no-align --tuples-only <<'SQL'
select 'column', table_name, column_name, udt_name, character_maximum_length, numeric_precision, numeric_scale,
  datetime_precision, is_nullable, column_default
from information_schema.columns where table_schema = 'public' and table_name <> 'products' order by 2, 3;
select 'index', tablename, indexdef from pg_indexes where schemaname = 'public' and tablename <> 'products' order by 2, 3;
select 'constraint', conrelid::regclass::text, pg_get_constraintdef(oid) from pg_constraint
where connamespace = 'public'::regnamespace and conrelid::regclass::text <> 'products' order by 2, 3;
SQL
}

upgrade() {
  local new=${database%/*}/new_install
  stop

  echo '::group::Turn on the features that keep tables, on the release'
  case "$APP_LANGUAGE" in
    rust) "$(dirname "$0")/verify-email.sh" ;;
    php) composer require laravel/ai laravel/sanctum </dev/null ;;
  esac
  install_features
  turn_on_features
  artisan migrate
  start
  sign_in
  visit -f -o /dev/null --json '{"name": "By price", "query": "sort=price"}' "$url/admin/products/saved-views"
  stop
  echo '::endgroup::'

  echo '::group::Upgrade'
  export GOPRIVATE=halogenhq.dev
  require_checkout "$UPGRADE"
  if [ "$APP_LANGUAGE" = go ]; then go mod tidy; fi
  if [ "$APP_LANGUAGE" = php ]; then artisan vendor:publish --tag=halogen-assets --force; fi
  follow_guide
  artisan migrate
  artisan halogen:doctor --strict
  echo '::endgroup::'

  # On a new database. A minor may change a snapshot, which a team reviews, so the first run writes it again.
  echo '::group::Test'
  rm -rf tests/snapshots admin/testdata/snapshots
  case "$APP_LANGUAGE" in
    rust) cargo test || cargo test ;;
    go) go test ./... || go test ./... ;;
    php) php artisan test ;;
  esac
  echo '::endgroup::'

  echo '::group::Open the panel with what the release saved'
  start
  sign_in
  visit -fL -o "$scratch/products.html" "$url/admin/products"
  grep -qF 'Desk Lamp' "$scratch/products.html" || fail 'The list lost the lamp.'
  visit -f "$url/admin/saved-views" | jq -e 'any(.name == "By price")' || fail 'The view of the list is gone.'
  stop
  echo '::endgroup::'

  echo '::group::Compare the tables with a new install'
  rm -r database/migrations
  cp -R "$scratch/migrations" database/migrations
  install_features
  psql "$database" --quiet --command 'create database new_install'
  DATABASE_URL=$new DB_URL=$new artisan migrate
  diff <(tables "$new") <(tables "$database") || fail 'The upgraded tables (>) differ from those of a new install (<).'
  echo '::endgroup::'
}
