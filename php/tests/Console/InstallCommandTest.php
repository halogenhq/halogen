<?php

declare(strict_types=1);

use App\Models\User;
use Halogen\Panel;
use Halogen\Panels;
use Halogen\React\React;
use Halogen\Svelte\Svelte;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\MigratedTables;
use Halogen\Vue\Vue;
use Illuminate\Database\Eloquent\Concerns\HasUuids;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Support\Composer;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\ServiceProvider;
use Mockery\MockInterface;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(ScratchTestCase::class);

it('names the extension that the search needs on PostgreSQL', function () {
    $extension = 'The search needs an extension of PostgreSQL: https://halogenhq.dev/php/docs/0.x/reference/databases#turning-on-accents-in-postgresql';
    $default = config('database.default');
    config()->set('database.connections.absent', ['driver' => 'pgsql', 'host' => '127.0.0.1', 'port' => 1, 'database' => 'absent', 'username' => 'absent', 'password' => '']);
    config()->set('database.default', 'absent');
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])->expectsOutputToContain($extension)->assertSuccessful();

    config()->set('database.connections.absent.driver', 'sqlite');
    ScratchTestCase::command('halogen:install', ['panel' => 'desk', '--renderer' => PlainRenderer::class])->doesntExpectOutputToContain($extension)->assertSuccessful();
    config()->set('database.default', $default);
});

it('writes a panel that serves its login, and that every user enters in development alone', function () {
    /** @var ScratchTestCase $this */
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])
        ->expectsOutputToContain('[app/Providers/AdminPanelProvider.php] created.')
        ->expectsOutputToContain('Your panel is ready. Next:')
        ->expectsOutputToContain('1. php artisan make:halogen-user')
        ->expectsOutputToContain('2. php artisan serve')
        ->expectsOutputToContain('Then open http://localhost:8000/admin')
        ->doesntExpectOutputToContain('artisan migrate')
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
    config(['app.url' => 'https://ann:secret@example.com/shop/?theme=dark']);
    ScratchTestCase::command('halogen:install', ['panel' => 'back-office', '--renderer' => '\\'.PlainRenderer::class])->expectsOutputToContain('1. php artisan make:halogen-user --panel=back-office')->expectsOutputToContain('Then open https://example.com/shop/back-office')->assertSuccessful();

    expect(File::get(app_path('Providers/BackOfficePanelProvider.php')))
        ->toContain('class BackOfficePanelProvider extends PanelProvider', "Panel::make('back-office')", "->accessFor('open-back-office')")
        ->and(File::get(base_path('tests/Feature/BackOfficePanelTest.php')))->toContain('class BackOfficePanelTest extends TestCase', "assertPanelBoots('back-office')")
        ->and(File::get(base_path('phpstan.neon')))->toContain('parseModelCastsMethod: true');
});

it('writes a bell, and the migration of its table once', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--notifications' => true])->expectsOutputToContain('The migration of the [notifications] table created.')->assertSuccessful();
    ScratchTestCase::command('halogen:install', ['panel' => 'desk', '--renderer' => PlainRenderer::class, '--notifications' => true])->expectsOutputToContain('has a migration, which stays as it is')->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toContain("->accessFor('open-admin')\n            ->databaseNotifications()\n            ->discover(")
        ->and(File::glob(database_path('migrations/*_create_notifications_table.php')))->toHaveCount(1);
});

it('adds a feature to a panel that exists, which it leaves as it is, without asking who draws it', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])->assertSuccessful();
    $written = File::get(app_path('Providers/AdminPanelProvider.php'));

    ScratchTestCase::command('halogen:install', ['--saved-views' => true, '--activity-log' => true])
        ->expectsOutputToContain('The migrations for --saved-views published.')
        ->expectsOutputToContain('[app/Providers/AdminPanelProvider.php] exists, and stays as it is.')
        ->expectsOutputToContain('Add to the panel: ->activityLog()->savedViews()')
        ->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toBe($written);
});

it("names the command of a coding agent's skill where the application keeps skills", function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])->doesntExpectOutputToContain('--agents')->assertSuccessful();

    File::ensureDirectoryExists(base_path('.agents/skills/laravel-best-practices'));
    ScratchTestCase::command('halogen:install', ['panel' => 'desk', '--renderer' => PlainRenderer::class])->expectsOutputToContain('For your coding agent: php artisan halogen:install desk --agents')->assertSuccessful();
    ScratchTestCase::command('halogen:install', ['panel' => 'office', '--renderer' => PlainRenderer::class, '--agents' => true])->doesntExpectOutputToContain('For your coding agent')->assertSuccessful();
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
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--saved-views' => true])->expectsOutputToContain('The migrations for --saved-views published.')->assertSuccessful();
    ScratchTestCase::command('halogen:install', ['panel' => 'desk', '--renderer' => PlainRenderer::class, '--saved-views' => true])->expectsOutputToContain('The migrations for --saved-views exist, and stay as they are.')->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toContain("->accessFor('open-admin')\n            ->savedViews()\n            ->discover(")
        ->and(File::glob(database_path('migrations/*_create_halogen_saved_views_table.php')))->toHaveCount(1);
});

it('writes no second migration for a table that the application renamed', function () {
    File::put(database_path('migrations/2027_01_02_000000_rename_the_tables_of_halogen.php'), "<?php // Schema::rename('saved_views', 'halogen_saved_views');");
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--saved-views' => true, '--dashboard-layouts' => true])
        ->expectsOutputToContain('The migrations for --saved-views exist, and stay as they are.')
        ->expectsOutputToContain('The migrations for --dashboard-layouts published.')
        ->assertSuccessful();
});

it('keeps how each user arranges the dashboards, and writes the migration of their table once', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--dashboard-layouts' => true])
        ->expectsOutputToContain('The migrations for --dashboard-layouts published.')
        ->expectsOutputToContain('1. php artisan migrate')
        ->assertSuccessful();
    ScratchTestCase::command('halogen:install', ['panel' => 'desk', '--renderer' => PlainRenderer::class, '--dashboard-layouts' => true])->expectsOutputToContain('The migrations for --dashboard-layouts exist, and stay as they are.')->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toContain("->accessFor('open-admin')\n            ->dashboardLayouts()\n            ->discover(")
        ->and(File::glob(database_path('migrations/*_create_halogen_dashboard_layouts_table.php')))->toHaveCount(1);
});

it('publishes the tables of the activity log, the discussions and the drafts', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--activity-log' => true, '--discussions' => true, '--collaboration' => true])
        ->expectsOutputToContain('The migrations for --activity-log published.')
        ->expectsOutputToContain('The migrations for --discussions published.')
        ->expectsOutputToContain('The migrations for --collaboration published.')
        ->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toContain("->databaseNotifications()\n            ->activityLog()\n            ->discussions()\n            ->discussionMutes()\n            ->collaborationDrafts()\n            ->discover(")
        ->and(File::glob(database_path('migrations/*_create_halogen_activity_log_table.php')))->toHaveCount(1)
        ->and(File::glob(database_path('migrations/*_create_halogen_discussion_messages_table.php')))->toHaveCount(1)
        ->and(File::glob(database_path('migrations/*_create_halogen_discussion_mutes_table.php')))->toHaveCount(1)
        ->and(File::glob(database_path('migrations/*_create_halogen_collaboration_drafts_table.php')))->toHaveCount(1)
        ->and(File::glob(database_path('migrations/*_create_halogen_import_rows_table.php')))->toBe([]);
});

it('publishes the tables of the access tokens and of OAuth', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--ai' => true])->expectsOutputToContain('The migrations for --ai published.')->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toContain("->accessFor('open-admin')\n            ->accessTokens()\n            ->discover(")
        ->and(File::glob(database_path('migrations/*_create_halogen_access_tokens_table.php')))->toHaveCount(1)
        ->and(File::glob(database_path('migrations/*_create_halogen_oauth_tables.php')))->toHaveCount(1);
});

it('gives the panel an assistant, whose screens the users keep', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--assistant' => true])->expectsOutputToContain('The migrations for --assistant published.')->assertSuccessful();

    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toContain("use Halogen\Assistant\Assistant;\nuse Halogen\Panel;")
        ->toContain("->assistant(Assistant::make()->provider(config()->string('ai.default')))\n            ->screens()\n            ->discover(")
        ->and(File::glob(database_path('migrations/*_create_halogen_conversations_tables.php')))->toHaveCount(1);
});

it('publishes no migration twice', function () {
    $kept = ['--activity-log' => true, '--discussions' => true, '--collaboration' => true, '--ai' => true, '--assistant' => true];
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, ...$kept])->assertSuccessful();
    $written = File::glob(database_path('migrations/*_create_*'));
    $again = ScratchTestCase::command('halogen:install', $kept);
    foreach (array_keys($kept) as $option) {
        $again->expectsOutputToContain("The migrations for {$option} exist, and stay as they are.");
    }
    $again->assertSuccessful()->run();

    expect(File::glob(database_path('migrations/*_create_*')))->toBe($written);
});

it('names the migrations of Laravel that hold a number for users whose keys are text', function () {
    config(['auth.providers.users.model' => TextKeyed::class]);
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--notifications' => true, '--ai' => true])
        ->expectsOutputToContain('`uuidMorphs`')
        ->assertSuccessful();
});

it('keeps the files that exist', function () {
    File::ensureDirectoryExists(app_path('Providers'));
    File::put(app_path('Providers/AdminPanelProvider.php'), 'mine');
    File::put(base_path('phpstan.neon.dist'), "parameters:\n    level: 5\n");

    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])
        ->expectsOutputToContain('[app/Providers/AdminPanelProvider.php] exists, and stays as it is.')
        ->expectsOutputToContain('set `parseModelCastsMethod: true`')
        ->expectsOutputToContain('add `vendor/halogen/halogen/extension.neon` to its includes')
        ->assertSuccessful();
    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toBe('mine')
        ->and(File::exists(base_path('phpstan.neon')))->toBeFalse();
});

/** Composer without Larastan, whose install succeeds or fails. */
function withoutLarastan(bool $installs = true): MockInterface
{
    $composer = Mockery::mock(Composer::class);
    $composer->allows(['hasPackage' => false, 'requirePackages' => $installs]);
    app()->instance('composer', $composer);

    return $composer;
}

it('offers to install what PHPStan reads the columns with, and writes its settings', function () {
    $composer = withoutLarastan();
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])
        ->expectsConfirmation('Install Larastan, so that PHPStan checks the name and the type of each column?', 'yes')
        ->assertSuccessful();

    $composer->shouldHaveReceived('requirePackages')->withArgs(fn (array $packages, bool $dev): bool => $packages === ['larastan/larastan'] && $dev)->once();
    expect(File::get(base_path('phpstan.neon')))->toContain('vendor/halogen/halogen/extension.neon', 'parseModelCastsMethod: true');
});

it('names the command that installs it to whoever declines, and where nobody answers', function () {
    $composer = withoutLarastan();
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])
        ->expectsConfirmation('Install Larastan, so that PHPStan checks the name and the type of each column?', 'no')
        ->expectsOutputToContain('composer require --dev larastan/larastan')
        ->assertSuccessful();
    ScratchTestCase::command('halogen:install', ['panel' => 'desk', '--renderer' => PlainRenderer::class, '--no-interaction' => true])
        ->expectsOutputToContain('composer require --dev larastan/larastan')
        ->assertSuccessful();

    $composer->shouldNotHaveReceived('requirePackages');
    expect(File::exists(base_path('phpstan.neon')))->toBeFalse();
});

it('goes on when Composer fails', function () {
    withoutLarastan(installs: false);
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])
        ->expectsConfirmation('Install Larastan, so that PHPStan checks the name and the type of each column?', 'yes')
        ->expectsOutputToContain('composer require --dev larastan/larastan')
        ->expectsOutputToContain('Your panel is ready.')
        ->assertSuccessful();

    expect(File::exists(base_path('phpstan.neon')))->toBeFalse();
});

it('advises a developer who runs PHPStan on what it lacks', function () {
    app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open')->definition());
    $doctor = function (): string {
        expect(Artisan::call('halogen:doctor', ['--strict' => true]))->toBe(0);

        return Artisan::output();
    };
    File::put(base_path('phpstan.neon'), "parameters:\n    level: 4\n");
    expect($doctor())->not()->toContain('PHPStan');
    $composer = app('composer');

    app()->detectEnvironment(fn (): string => 'local');
    expect($doctor())->toContain('PHPStan runs at level 4', 'parseModelCastsMethod: true', 'add `vendor/halogen/halogen/extension.neon` to its includes', 'No problems found.');
    File::put(base_path('phpstan.neon'), "parameters:\n    level: max\n    parseModelCastsMethod: true\n");
    expect($doctor())->toContain('extension.neon');
    $composer->modify(fn (array $composer): array => [...$composer, 'require-dev' => ['larastan/larastan' => '^3.0', 'phpstan/extension-installer' => '^1.4']]);
    expect($doctor())->not()->toContain('PHPStan');
    $composer->modify(fn (array $composer): array => [...$composer, 'require-dev' => ['larastan/larastan' => '^3.0']]);
    File::put(base_path('phpstan.neon'), "includes:\n    - vendor/halogen/halogen/extension.neon\nparameters:\n    level: max\n    parseModelCastsMethod: true\n");
    expect($doctor())->not()->toContain('PHPStan');
    withoutLarastan();
    expect($doctor())->toContain('composer require --dev larastan/larastan');
    Artisan::call('halogen:doctor', ['--json' => true]);
    $report = json_decode(Artisan::output(), associative: true);
    expect(data_get($report, 'problems'))->toBe(0)->and(data_get($report, 'analysis.0'))->toContain('larastan/larastan');
    File::delete(base_path('phpstan.neon'));
    expect($doctor())->not()->toContain('PHPStan');
    app()->detectEnvironment(fn (): string => 'testing');
});

it('asks for the renderer by its name', function (string $id, string $name, string $class) {
    ScratchTestCase::command('halogen:install')
        ->expectsChoice('Which renderer draws the panel?', $id, ['react' => 'React', 'vue' => 'Vue', 'svelte' => 'Svelte'])
        ->assertSuccessful();
    ScratchTestCase::command('halogen:install', ['panel' => 'desk', '--renderer' => $id, '--no-interaction' => true])->assertSuccessful();

    foreach (['Admin', 'Desk'] as $panel) {
        expect(File::get(app_path("Providers/{$panel}PanelProvider.php")))->toContain("use {$class};", "->renderer({$name}::class)");
    }
})->with([
    ['react', 'React', React::class],
    ['vue', 'Vue', Vue::class],
    ['svelte', 'Svelte', Svelte::class],
]);

it('refuses what is no renderer', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => Panels::class])->expectsOutputToContain('is no renderer: pass react, vue or svelte')->assertFailed();
    ScratchTestCase::command('halogen:install', ['--no-interaction' => true])->expectsOutputToContain('with --renderer: react, vue or svelte')->assertFailed();
    ScratchTestCase::command('halogen:install', ['panel' => 'Back Office', '--renderer' => PlainRenderer::class])->expectsOutputToContain('kebab case')->assertFailed();
});

it('starts with the migrations where the users have no table, or where it wrote one', function () {
    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class, '--saved-views' => true])->expectsOutputToContain('1. php artisan migrate')->assertSuccessful();
    MigratedTables::$paths = [];
    Schema::rename('users', 'former_users');
    ScratchTestCase::command('halogen:install', ['panel' => 'desk', '--renderer' => PlainRenderer::class])
        ->expectsOutputToContain('1. php artisan migrate')
        ->expectsOutputToContain('2. php artisan make:halogen-user')
        ->assertSuccessful();
});

it('writes from the application\'s own stubs', function () {
    File::ensureDirectoryExists(base_path('stubs/halogen'));
    File::put(base_path('stubs/halogen/panel-provider.stub'), 'ours: {{ id }}');

    ScratchTestCase::command('halogen:install', ['--renderer' => PlainRenderer::class])->assertSuccessful();
    expect(File::get(app_path('Providers/AdminPanelProvider.php')))->toBe('ours: admin');
});

final class TextKeyed extends Authenticatable
{
    use HasUuids;
}
