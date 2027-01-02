<?php

declare(strict_types=1);

use Halogen\Assistant\Assistant;
use Halogen\DashboardLayouts\DashboardLayout;
use Halogen\Eloquent\UserTable;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\SavedViews\SavedView;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\MigratedTables;
use Halogen\Tests\TestCase;
use Illuminate\Database\Eloquent\Concerns\HasUuids;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Foundation\Auth\User;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Schema;

uses(TestCase::class);

afterEach(function () {
    MigratedTables::$paths = [];
    foreach (['halogen_conversation_messages', ...array_column(UserTable::cases(), 'value'), 'patrons'] as $table) {
        Schema::dropIfExists($table);
    }
});

/** @param class-string<User> $model */
function panelOfPatrons(string $model): PanelDefinition
{
    config(['auth.guards.patrons' => ['driver' => 'session', 'provider' => 'patrons'], 'auth.providers.patrons' => ['driver' => 'eloquent', 'model' => $model]]);
    Schema::create('patrons', function (Blueprint $table) use ($model): void {
        (new $model)->getKeyType() === 'string' ? $table->uuid('id')->primary() : $table->id();
        $table->string('name');
        $table->timestamps();
    });
    $panels = app(Panels::class);
    $panels->add(Panel::make('site')->renderer(PlainRenderer::class)->accessFor('open')->definition());
    $panel = Panel::make('patrons')->guard('patrons')->renderer(PlainRenderer::class)->accessFor('open')
        ->savedViews()->dashboardLayouts()->databaseNotifications()->discussions()->discussionMutes()->assistant(Assistant::make())->screens()->definition();
    $panels->add($panel);

    return $panel;
}

function migrateAgain(): void
{
    foreach (['halogen_conversation_messages', ...array_column(UserTable::cases(), 'value')] as $table) {
        Schema::dropIfExists($table);
    }
    foreach (['halogen_saved_views', 'halogen_dashboard_layouts', 'conversations', 'discussion_messages', 'discussion_mutes'] as $name) {
        foreach (File::glob(dirname(__DIR__)."/database/migrations/*_{$name}_table*.php") as $path) {
            $migration = require $path;
            assert($migration instanceof Migration && method_exists($migration, 'up'));
            $migration->up();
        }
    }
}

it('keeps rows of the users of the panel\'s own guard', function (string $model) {
    /** @var class-string<User> $model */
    $panel = panelOfPatrons($model);
    $problems = UserTable::problems($panel);
    expect($problems)->toHaveCount(count(UserTable::cases()))
        ->and($problems[0])->toContain('The [patrons] panel keeps its users in [patrons]', DB::getDriverName() === 'sqlite' ? "dropForeign(['user_id'])" : "dropForeign('halogen_saved_views_user_id_foreign')");

    migrateAgain();
    expect(UserTable::problems($panel))->toBe([])
        ->and(UserTable::problems(app(Panels::class)->get('site')))->toBe([]);

    $ann = $model::query()->forceCreate(['name' => 'Ann']);
    SavedView::query()->create(['user_id' => $ann->getKey(), 'panel' => 'patrons', 'resource' => 'orders', 'name' => 'Late', 'state' => []]);
    DashboardLayout::query()->create(['user_id' => $ann->getKey(), 'panel' => 'patrons', 'dashboard' => '', 'widgets' => []]);
    expect(SavedView::query()->sole()->user_id)->toBe($ann->getKey())->and(DashboardLayout::query()->sole()->user_id)->toBe($ann->getKey());
})->with([Member::class, MemberByUuid::class]);

class Member extends User
{
    protected $table = 'patrons';
}

final class MemberByUuid extends Member
{
    use HasUuids;
}
