<?php

declare(strict_types=1);

use App\Models\User;
use Halogen\Accounts\Registration;
use Halogen\Cluster;
use Halogen\FormPage;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Halogen\PanelProvider;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Str;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(ScratchTestCase::class);

function panelAt(string ...$pages): PanelDefinition
{
    $pages = array_map(fn (string $page): string => ScratchTestCase::written($page, PanelPage::class), array_values($pages));

    return Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->pages($pages)->definition();
}

/** @param list<string> $expected */
it('writes a page of each kind that boots', function (string $name, ?string $kind, array $expected) {
    $page = "App\\Admin\\Pages\\{$name}Page";
    ScratchTestCase::command('make:halogen-page', ['name' => $name, ...$kind === null ? [] : [$kind => true]])->expectsOutputToContain("Add [{$page}::class]")->assertSuccessful();

    expect(File::get(app_path("Admin/Pages/{$name}Page.php")))->toContain('namespace App\Admin\Pages;', "return 'open-admin';", ...$expected)
        ->and(File::exists(app_path("Admin/Pages/{$name}Data.php")))->toBe($kind !== null);
    Gate::define('open-admin', fn (): bool => true);
    app(Panels::class)->add(panelAt($page));
    ScratchTestCase::assertPanelBoots();
})->with([
    'plain' => ['Status', null, ['/** @extends Page<NoInput> */', 'class StatusPage extends Page']],
    'form' => ['Settings', '--form', ['/** @extends FormPage<SettingsData> */', "return new SettingsData(title: 'Settings');", 'public function submit(SettingsData $data): void']],
    'read-only' => ['About', '--read-only', ['/** @extends Page<AboutData> */', 'TextEntry::make($data->title),']],
]);

/** @param list<string> $expected */
it('writes a page of a record, and says which line lists it', function (string $name, bool $isForm, array $expected) {
    ScratchTestCase::model("{$name}Author", 'chapters');
    ScratchTestCase::command('make:halogen-page', ['name' => $name, '--record' => "{$name}Author", '--form' => $isForm])
        ->expectsOutputToContain("Add [SubNavigationPage::page({$name}Page::class)] to the recordSubNavigation() of {$name}AuthorResource")
        ->assertSuccessful();

    $model = lcfirst($name).'Author';
    expect(File::get(app_path("Admin/Pages/{$name}Page.php")))->toContain("use App\\Models\\{$name}Author;", "public function mount({$name}Author \${$model}): {$name}Data", ...$expected)
        ->and(File::exists(app_path("Admin/Pages/{$name}Data.php")))->toBeTrue();

    ScratchTestCase::command('make:halogen-resource', ['model' => "{$name}Author", '--no-interaction' => true])->assertSuccessful();
    $path = app_path("Admin/{$name}AuthorResource.php");
    File::put($path, Str::replaceLast('}', "\n    public function recordSubNavigation(): array\n    {\n        return [\\Halogen\\Navigation\\SubNavigationPage::page(Pages\\{$name}Page::class)];\n    }\n}", File::get($path)));
    Gate::define('open-admin', fn (): bool => true);
    app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([ScratchTestCase::written("App\\Admin\\{$name}AuthorResource", Resource::class)])->definition());
    ScratchTestCase::assertPanelBoots();
})->with([
    'read-only' => ['Masthead', false, ['/** @extends RecordPage<MastheadAuthor, MastheadData> */', 'TextEntry::make($data->title),']],
    'form' => ['Byline', true, ['class BylinePage extends RecordFormPage', 'public function submit(BylineAuthor $bylineAuthor, BylineData $data): void']],
]);

it('writes a custom page with its component, its schema and the build of the module', function () {
    app(Panels::class)->add(panelAt());
    File::put(base_path('package.json'), "{\n  \"private\": true,\n  \"scripts\": {\n    \"build\": \"vite build\"\n  },\n  \"dependencies\": {}\n}\n");
    ScratchTestCase::command('make:halogen-page', ['name' => 'TeamCalendar', '--custom' => true])
        ->expectsOutputToContain('npm install --save-dev @acme/plain vite json-schema-to-typescript')
        ->expectsOutputToContain('from which [npm run types:halogen] writes their TypeScript')
        ->expectsOutputToContain("->assetModules([AssetModule::make('/build/halogen-extensions/extensions.js')->pages(['TeamCalendar'])])")
        ->assertSuccessful();

    expect(File::get(app_path('Admin/Pages/TeamCalendarPage.php')))->toContain('class TeamCalendarPage extends CustomPage', "return 'TeamCalendar';", 'public function props(Request $request): array')
        ->and(File::get(resource_path('js/halogen/pages/team-calendar.js')))->toBe("export default function TeamCalendar() {} // TeamCalendarProps from '../team-calendar.schema'\n")
        ->and(array_keys(File::json(resource_path('js/halogen/team-calendar.schema.json'))))->toBe(['$schema', 'title', 'description', 'type', 'properties', 'additionalProperties'])
        ->and(File::get(resource_path('js/halogen-extensions.ts')))->toBe(<<<'JS'
            // Registers the host's components and pages with the panel, which loads it through `assetModules()`.
            import { registerHalogenPage } from '@halogenhq/core/registry';

            registerHalogenPage('TeamCalendar', () => import('./halogen/pages/team-calendar'));

            JS)
        ->and(File::get(base_path('vite.halogen.config.ts')))->toContain("entry: 'resources/js/halogen-extensions.ts'", "outDir: 'public/build/halogen-extensions'", "external: ['@halogenhq/core', '@halogenhq/core/registry', '@inertiajs/core', '@tiptap/core', 'plain']")
        ->and(File::get(base_path('package.json')))->toBe("{\n  \"private\": true,\n  \"scripts\": {\n    \"build\": \"vite build && npm run build:halogen\",\n    \"build:halogen\": \"vite build --config vite.halogen.config.ts\",\n    \"watch:halogen\": \"vite build --config vite.halogen.config.ts --watch\",\n    \"types:halogen\": \"json2ts -i \\\"resources/js/halogen/*.schema.json\\\" -o resources/js/halogen --unreachableDefinitions\"\n  },\n  \"dependencies\": {}\n}\n");
});

it('refuses two kinds, a component of no custom page and what exists', function () {
    ScratchTestCase::command('make:halogen-page', ['name' => 'Settings', '--form' => true, '--custom' => true])->expectsOutputToContain('pass one of --form and --custom');
    ScratchTestCase::command('make:halogen-page', ['name' => 'Settings', '--element' => true])->expectsOutputToContain('pass --custom');
    ScratchTestCase::command('make:halogen-page', ['name' => 'Settings', '--custom' => true])->expectsOutputToContain('No panel has the ID [admin]');
    ScratchTestCase::command('make:halogen-page', ['name' => 'Settings', '--custom' => true, '--record' => Publication::class])->expectsOutputToContain('--record writes a page of a record');
    ScratchTestCase::command('make:halogen-page', ['name' => 'Settings', '--record' => 'Nobody'])->expectsOutputToContain('is no Eloquent model');
    File::ensureDirectoryExists(app_path('Admin/Pages'));
    File::put(app_path('Admin/Pages/SettingsData.php'), 'mine');
    ScratchTestCase::command('make:halogen-page', ['name' => 'Settings', '--form' => true])->expectsOutputToContain('[App\Admin\Pages\SettingsData] already exists.');

    expect(File::get(app_path('Admin/Pages/SettingsData.php')))->toBe('mine')->and(File::exists(app_path('Admin/Pages/SettingsPage.php')))->toBeFalse();
});

it('writes a cluster', function () {
    ScratchTestCase::command('make:halogen-cluster', ['name' => 'Website'])->expectsOutputToContain('Return [App\Admin\Clusters\WebsiteCluster::class] from the cluster()')->assertSuccessful();

    $cluster = new (ScratchTestCase::written('App\Admin\Clusters\WebsiteCluster', Cluster::class));
    expect([$cluster->slug(), $cluster->title(), $cluster->navigationIcon()])->toBe(['website', 'Website', Icon::LayoutGrid]);
});

it('writes the profile and the registration, which the panel serves', function () {
    ScratchTestCase::command('make:halogen-page', ['name' => 'Profile', '--profile' => true])->expectsOutputToContain('Call profile(ProfilePage::class)')->assertSuccessful();
    ScratchTestCase::command('make:halogen-page', ['name' => 'SignUp', '--registration' => true])->expectsOutputToContain('Call registration(SignUpPage::class)')->assertSuccessful();
    /** @var class-string<FormPage<*>> $profile */
    $profile = ScratchTestCase::written('App\Admin\Pages\ProfilePage', FormPage::class);
    /** @var class-string<Registration<*>> $registration */
    $registration = ScratchTestCase::written('App\Admin\Pages\SignUpPage', Registration::class);
    Gate::define('open-admin', fn (): bool => true);
    app()->register(new class(app(), $profile, $registration) extends PanelProvider
    {
        /**
         * @param  class-string<FormPage<*>>  $profile
         * @param  class-string<Registration<*>>  $registration
         */
        public function __construct(Application $app, private readonly string $profile, private readonly string $registration)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            return Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->profile($this->profile)->registration($this->registration);
        }
    });
    ScratchTestCase::assertPanelBoots();

    $account = ['name' => 'Ada', 'email' => 'ada@example.com', 'password' => 'correct horse battery', 'password_confirmation' => 'correct horse battery'];
    postJson('/admin/register', $account)->assertRedirect();
    $user = User::query()->sole();
    assertAuthenticatedAs($user);
    // As the next request would find it.
    app()->forgetScopedInstances();
    patchJson('/admin/profile', ['name' => 'Ada L.', 'email' => 'new@example.com'])->assertJsonValidationErrors('current_password');
    patchJson('/admin/profile', ['name' => 'Ada L.', 'email' => 'new@example.com', 'current_password' => 'correct horse battery'])->assertRedirect();
    expect($user->refresh()->only('name', 'email'))->toBe(['name' => 'Ada L.', 'email' => 'new@example.com']);
});

it('writes the pages that open a tenant and edit it, which nobody opens before their ability', function () {
    ScratchTestCase::command('make:halogen-page', ['name' => 'RegisterStore', '--tenant-registration' => true])->expectsOutputToContain('no tenant: name its model with --model');
    ScratchTestCase::command('make:halogen-page', ['name' => 'RegisterStore', '--tenant-registration' => true, '--model' => Publication::class])
        ->expectsOutputToContain('Call tenantRegistration(RegisterStorePage::class)')
        ->expectsOutputToContain('Define the ability [create-publication]')
        ->assertSuccessful();
    ScratchTestCase::command('make:halogen-page', ['name' => 'EditStore', '--tenant-profile' => true, '--model' => Publication::class])->expectsOutputToContain('Call tenantProfile(EditStorePage::class)')->assertSuccessful();
    $opens = ScratchTestCase::written('App\Admin\Pages\RegisterStorePage', FormPage::class);
    $edits = ScratchTestCase::written('App\Admin\Pages\EditStorePage', FormPage::class);
    /** @var list<FormPage<*>> $pages */
    $pages = [app($opens), app($edits)];
    expect(array_merge(...array_map(fn (FormPage $page): array => [$page->slug(), $page->ability()], $pages)))->toBe(['new', 'create-publication', 'publication', 'update-publication']);

    Gate::define('open-admin', fn (): bool => true);
    Gate::define('create-publication', fn (): bool => true);
    Gate::define('update-publication', fn (): bool => true);
    config(['auth.providers.users.model' => Editor::class]);
    Schema::create('publications', function (Blueprint $table): void {
        $table->id();
        $table->string('name');
        $table->string('slug')->unique();
        $table->timestamps();
    });
    Schema::create('publication_user', function (Blueprint $table): void {
        $table->foreignId('publication_id');
        $table->foreignId('user_id');
    });
    $editor = Editor::query()->forceCreate(['name' => 'Ada', 'email' => 'ada@example.com', 'password' => 'secret']);
    app()->register(new class(app(), $opens, $edits) extends PanelProvider
    {
        /**
         * @param  class-string<FormPage<*>>  $opens
         * @param  class-string<FormPage<*>>  $edits
         */
        public function __construct(Application $app, private readonly string $opens, private readonly string $edits)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            return Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->tenantRegistration($this->opens)->tenantProfile($this->edits);
        }
    });
    ScratchTestCase::assertPanelBoots();

    actingAs($editor);
    patchJson('/admin/new', ['name' => 'The Anvil', 'slug' => 'login'])->assertJsonValidationErrors('slug');
    patchJson('/admin/new', ['name' => 'The Anvil', 'slug' => 'anvil'])->assertRedirect('/admin/anvil');
    patchJson('/admin/anvil/publication', ['name' => 'Anvil Weekly'])->assertRedirect();
    expect($editor->publications()->sole()->only('name', 'slug'))->toBe(['name' => 'Anvil Weekly', 'slug' => 'anvil']);
});
