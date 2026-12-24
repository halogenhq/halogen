<?php

declare(strict_types=1);

use App\Models\User;
use Halogen\Panels;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Illuminate\Support\Facades\File;
use Illuminate\Support\ServiceProvider;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(ScratchTestCase::class);

it('writes a panel that serves its login, and that every user enters in development alone', function () {
    /** @var ScratchTestCase $this */
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])
        ->expectsOutputToContain('[app/Providers/AdminPanelProvider.php] created.')
        ->expectsOutputToContain('Admin is at [/admin].')
        ->expectsOutputToContain('open-admin')
        ->assertSuccessful();
    expect(require base_path('bootstrap/providers.php'))->toBe(['App\Providers\AdminPanelProvider']);

    app()->register(ScratchTestCase::written('App\Providers\AdminPanelProvider', ServiceProvider::class));
    get('/admin/login')->assertOk();
    $this->assertPanelBoots();

    actingAs(User::query()->forceCreate(['name' => 'Ada Lovelace', 'email' => 'ada@example.com', 'password' => 'secret-password']));
    get('/admin')->assertOk();
    app()->detectEnvironment(fn (): string => 'production');
    get('/admin')->assertForbidden();
    app()->detectEnvironment(fn (): string => 'testing');
});

it('writes a second panel, with its test and the setting that analysis needs', function () {
    ScratchTestCase::command('halogen:install', ['panel' => 'back-office', '--renderer' => '\\'.PlainRenderer::class])->assertSuccessful();

    expect(File::get(app_path('Providers/BackOfficePanelProvider.php')))
        ->toContain('class BackOfficePanelProvider extends PanelProvider', "Panel::make('back-office')", "->accessFor('open-back-office')")
        ->and(File::get(base_path('tests/Feature/BackOfficePanelTest.php')))->toContain('class BackOfficePanelTest extends TestCase', "assertPanelBoots('back-office')")
        ->and(File::get(base_path('phpstan.neon')))->toContain('parseModelCastsMethod: true');
});

it('writes a bell, and the migration of its table once', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--notifications' => true])->expectsOutputToContain('The migration of the [notifications] table created.')->assertSuccessful();
    ScratchTestCase::command('halogen:install', ['panel' => 'desk', '--renderer' => PlainRenderer::class, '--notifications' => true])->expectsOutputToContain('has a migration, which stays as it is')->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toContain("->accessFor('open-admin')\n            ->databaseNotifications()\n            ->resources([")
        ->and(File::glob(database_path('migrations/*_create_notifications_table.php')))->toHaveCount(1);
});

it("writes a coding agent's skill, for a panel that exists too", function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])->assertSuccessful();
    ScratchTestCase::command('halogen:install', ['--agents' => true])
        ->expectsOutputToContain('[.agents/skills/halogen-development/SKILL.md] created.')
        ->expectsOutputToContain('php artisan halogen:mcp')
        ->doesntExpectOutputToContain('AdminPanelProvider')
        ->assertSuccessful();
    expect(File::get(base_path('.agents/skills/halogen-development/SKILL.md')))->toStartWith("---\nname: halogen-development\n");

    File::put(base_path('.agents/skills/halogen-development/SKILL.md'), 'mine');
    ScratchTestCase::command('halogen:install', ['--agents' => true])->expectsOutputToContain('exists, and stays as it is')->assertSuccessful();
    expect(File::get(base_path('.agents/skills/halogen-development/SKILL.md')))->toBe('mine');
});

it('keeps the views of a list, and writes the migration of their table once', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--saved-views' => true])->expectsOutputToContain('The migration of the [saved_views] table created.')->assertSuccessful();
    ScratchTestCase::command('halogen:install', ['panel' => 'desk', '--renderer' => PlainRenderer::class, '--saved-views' => true])->expectsOutputToContain('has a migration, which stays as it is')->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toContain("->accessFor('open-admin')\n            ->savedViews()\n            ->resources([")
        ->and(File::glob(database_path('migrations/*_create_saved_views_table.php')))->toHaveCount(1);
});

it('publishes the tables of the activity log, the discussions and the drafts', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--activity-log' => true, '--discussions' => true, '--collaboration' => true])
        ->expectsOutputToContain('The migrations for --activity-log published.')
        ->expectsOutputToContain('The migrations for --discussions published.')
        ->expectsOutputToContain('The migrations for --collaboration published.')
        ->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toContain("->databaseNotifications()\n            ->activityLog()\n            ->discussions()\n            ->collaborationDrafts()\n            ->resources([")
        ->and(File::glob(database_path('migrations/*_create_halogen_activity_log_table.php')))->toHaveCount(1)
        ->and(File::glob(database_path('migrations/*_create_halogen_discussion_messages_table.php')))->toHaveCount(1)
        ->and(File::glob(database_path('migrations/*_create_halogen_collaboration_drafts_table.php')))->toHaveCount(1)
        ->and(File::glob(database_path('migrations/*_create_halogen_import_rows_table.php')))->toBe([]);
});

it('publishes the tables of the access tokens and of OAuth', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--ai' => true])->expectsOutputToContain('The migrations for --ai published.')->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toContain("->accessFor('open-admin')\n            ->accessTokens()\n            ->resources([")
        ->and(File::glob(database_path('migrations/*_create_halogen_access_tokens_table.php')))->toHaveCount(1)
        ->and(File::glob(database_path('migrations/*_create_halogen_oauth_tables.php')))->toHaveCount(1);
});

it('gives the panel an assistant, whose screens the users keep', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--assistant' => true])->expectsOutputToContain('The migrations for --assistant published.')->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toContain("use Halogen\Assistant\Assistant;\nuse Halogen\Panel;")
        ->toContain("->assistant(Assistant::make()->provider(config()->string('ai.default')))\n            ->screens()\n            ->resources([")
        ->and(File::glob(database_path('migrations/*_create_halogen_conversations_tables.php')))->toHaveCount(1);
});

it('keeps the files that exist', function () {
    File::ensureDirectoryExists(app_path('Providers'));
    File::put(app_path('Providers/AdminPanelProvider.php'), 'mine');
    File::put(base_path('phpstan.neon.dist'), "parameters:\n    level: 5\n");

    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])
        ->expectsOutputToContain('[app/Providers/AdminPanelProvider.php] exists, and stays as it is.')
        ->expectsOutputToContain('Set [parseModelCastsMethod: true]')
        ->assertSuccessful();
    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toBe('mine')
        ->and(File::exists(base_path('phpstan.neon')))->toBeFalse();
});

it('asks for the renderer, and refuses what is none', function () {
    ScratchTestCase::command('halogen:install')->expectsQuestion('Which class draws the panel?', PlainRenderer::class)->assertSuccessful();
    ScratchTestCase::command('halogen:install', ['--renderer' => Panels::class])->expectsOutputToContain('is no class that implements')->assertFailed();
    ScratchTestCase::command('halogen:install', ['--no-interaction' => true])->expectsOutputToContain('with --renderer')->assertFailed();
    ScratchTestCase::command('halogen:install', ['panel' => 'Back Office', '--renderer' => PlainRenderer::class])->expectsOutputToContain('kebab case')->assertFailed();
});

it('writes from the application\'s own stubs', function () {
    File::ensureDirectoryExists(base_path('stubs/halogen'));
    File::put(base_path('stubs/halogen/panel-provider.stub'), 'ours: {{ id }}');

    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])->assertSuccessful();
    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toBe('ours: admin');
});
