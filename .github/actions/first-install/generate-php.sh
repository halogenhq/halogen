#!/usr/bin/env bash
# Run in the application of follow.sh: generates a User resource and the other generators' output beside it, and checks
# them all with PHPStan and the tests that they come with.
set -euo pipefail

# PHPStan, whose settings `halogen:install` then writes, and the packages that the assistant, access tokens and a workbook
# need.
composer require --dev larastan/larastan </dev/null
composer require laravel/ai laravel/sanctum openspout/openspout </dev/null

# A model that belongs to one without a resource, whose panel still boots.
php artisan make:model Visit --migration
cat >"$(ls database/migrations/*_create_visits_table.php)" <<'PHP'
<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('visits', function (Blueprint $table) {
            $table->id();
            $table->foreignId('user_id')->constrained();
            $table->string('page');
            $table->timestamps();
        });
    }
};
PHP
cat >app/Models/Visit.php <<'PHP'
<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

class Visit extends Model
{
    /** @return BelongsTo<User, $this> */
    public function user(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }
}
PHP
php artisan migrate
php artisan make:halogen-resource Visit </dev/null | tee "$RUNNER_TEMP/visits.txt"
grep 'php artisan make:halogen-resource User' "$RUNNER_TEMP/visits.txt"
php artisan test

# What the plugin's test checks the props of its components with.
composer require --dev opis/json-schema </dev/null
while read -r command; do
  # shellcheck disable=SC2086
  php artisan $command </dev/null
done <<'COMMANDS'
halogen:install --activity-log --discussions --collaboration --ai --assistant
make:halogen-resource User
make:halogen-exporter User --xlsx
make:halogen-importer User
vendor:publish --tag=halogen-migrations
migrate
make:halogen-action Welcome --model=User --test
make:halogen-widget SalesOverview
make:halogen-widget StatsOverview
make:halogen-widget Chart --chart
make:halogen-widget Trend --chart --model=User
make:halogen-widget SalesChart --chart
make:halogen-widget UsersOverview --model=User
make:halogen-widget UsersChart --chart --model=User
make:halogen-widget RecentUsers --table --resource=UserResource
make:halogen-dashboard Sales
make:halogen-dashboard Home --home
make:halogen-page Reports
make:halogen-page Newsletter --form
make:halogen-page Usage --read-only
make:halogen-cluster Website
make:halogen-component MapPicker
make:halogen-plugin Notices --element
halogen:install write --renderer=react
COMMANDS

# What the commands print to add, for the tests that they write, and a policy that lets the action run.
sed -i \
  -e "s/^            ->savedViews()\$/&\\
            ->activityLog()->discussions()->collaborationDrafts()->accessTokens()\\
            ->assistant(\\\\Halogen\\\\Assistant\\\\Assistant::make()->provider(config()->string('ai.default')))->screens()\\
            ->plugins([\\\\App\\\\Admin\\\\Plugins\\\\Notices::make()])/" \
  app/Providers/AdminPanelProvider.php
grep 'Plugins\\Notices::make()' app/Providers/AdminPanelProvider.php
sed -i '/function table(/,/^    }/s/^        \]);$/        ])->recordActions([Actions\\Welcome::class]);/' app/Admin/UserResource.php
grep 'recordActions(\[Actions\\Welcome::class\])' app/Admin/UserResource.php
sed -i 's/return false;/return true;/' app/Policies/UserPolicy.php
sed -i '/markTestSkipped/d' tests/Feature/Admin/UserResourceTest.php

test -s phpstan.neon
vendor/bin/phpstan analyse --no-progress --memory-limit=1G
# An application that has PHPStan already, with the settings of Laravel's React starter kit but config/, whose
# filesystems.php the skeleton words another way.
cat >phpstan.neon <<'NEON'
includes:
    - vendor/larastan/larastan/extension.neon
    - vendor/nesbot/carbon/extension.neon

parameters:
    paths:
        - app/
        - bootstrap/app.php
        - database/
        - routes/

    level: 7
NEON
php artisan halogen:install </dev/null | tee "$RUNNER_TEMP/analysis.txt"
grep 'vendor/halogen/halogen/extension.neon' "$RUNNER_TEMP/analysis.txt"
grep 'parseModelCastsMethod: true' "$RUNNER_TEMP/analysis.txt"
sed -i \
  -e 's|^    - vendor/nesbot.*$|&\n    - vendor/halogen/halogen/extension.neon|' \
  -e 's|^    level: 7$|&\n    parseModelCastsMethod: true|' phpstan.neon
vendor/bin/phpstan analyse --no-progress --memory-limit=1G
# The first run writes the resource's schema for review. The second checks it.
php artisan test || test -s tests/snapshots/users.user.json
php artisan test
