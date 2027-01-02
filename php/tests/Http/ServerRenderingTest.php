<?php

declare(strict_types=1);

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\PanelTestCase;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Blade;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Vite;
use Inertia\Inertia;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(PanelTestCase::class);

const DRAWN = ['head' => ['<title data-inertia="title">Dashboard</title>'], 'body' => '<div data-server-rendered="true" id="app">Drawn on the server</div>'];

/** @param (Closure(Panel): mixed)|null $set */
function drawn(string $id = 'drawn', ?Closure $set = null): void
{
    app()->register(new class(app(), $id, $set) extends PanelProvider
    {
        /** @param (Closure(Panel): mixed)|null $set */
        public function __construct(Application $app, private readonly string $id, private readonly ?Closure $set)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            $panel = Panel::make($this->id)->renderer(PlainRenderer::class)->accessFor('open-admin')->ssr();
            if ($this->set !== null) {
                ($this->set)($panel);
            }

            return $panel;
        }
    }, force: true);
    Route::getRoutes()->refreshNameLookups();
}

function ada(): void
{
    actingAs((new User)->forceFill(['id' => 1, 'name' => 'Ada', 'role' => 'admin']));
}

/** @return list<array<mixed>> The pages that the server was asked for. */
function asked(): array
{
    /** @var list<array{Request, mixed}> $sent */
    $sent = Http::recorded()->values()->all();

    return array_map(fn (array $pair): array => $pair[0]->data(), $sent);
}

/** @return array{messages: array<string, array<string, string>>, versions: list<string>} */
function serverFiles(): array
{
    /** @var array{messages: array<string, array<string, string>>, versions: list<string>} */
    return File::json(base_path('bootstrap/ssr/halogen.json'), JSON_THROW_ON_ERROR);
}

function printed(string $command): string
{
    Artisan::call($command);

    return (string) preg_replace('/\s+/', ' ', Artisan::output());
}

beforeEach(function () {
    File::deleteDirectory(base_path('bootstrap/ssr'));
    config(['inertia.ssr.ensure_bundle_exists' => false]);
    Http::preventStrayRequests();
});

afterEach(fn () => File::deleteDirectory(base_path('bootstrap/ssr')));

it('asks the server for its pages with ssr() alone', function (string $path, bool $isEnabled, array $asked) {
    drawn();
    config(['inertia.ssr.enabled' => $isEnabled]);
    Http::fake(['127.0.0.1:13714/render' => Http::response(DRAWN)]);
    ada();

    $html = (string) get($path)->assertOk()->getContent();

    expect(array_column(asked(), 'component'))->toBe($asked)
        ->and(str_contains($html, 'Drawn on the server'))->toBe($asked !== [])
        ->and(str_contains($html, 'data-halogen-shell="app"'))->toBe($asked === [])
        ->and(substr_count($html, '<title'))->toBe($asked === [] ? 0 : 1)
        ->and(substr_count($html, 'id="app"'))->toBe(1);
})->with([
    'without ssr()' => ['/admin/posts', true, []],
    'with it' => ['/drawn', true, ['Halogen/Dashboard']],
    'without INERTIA_SSR_ENABLED' => ['/drawn', false, []],
]);

it("leaves a guest's page to the browser, and the application's own to its server", function () {
    drawn();
    Http::fake(['127.0.0.1:13714/render' => Http::response(DRAWN)]);
    // It's of the application's pages, and has Inertia ask for each.
    Inertia::disableSsr(false);

    get('/drawn/login')->assertOk()->assertDontSee('Drawn on the server')->assertSee('data-halogen-login', escape: false);
    expect(asked())->toBe([]);

    expect(Blade::render('@inertia', ['page' => ['component' => 'Welcome', 'props' => []]]))->toContain('Drawn on the server');
});

it('paints the shell where the server fails or declines', function (string $answer, int $status) {
    drawn();
    Http::fake(['127.0.0.1:13714/render' => Http::response($answer, $status)]);
    ada();

    get('/drawn')->assertOk()->assertSee('data-halogen-shell="app"', escape: false)->assertDontSee('Drawn on the server');
    expect(asked())->toHaveCount(1);
})->with([['{"error": "document is not defined"}', 500], ['null', 200]]);

it("doesn't ask Vite, which has the application's pages alone", function () {
    drawn();
    Http::fake();
    $hot = (string) tempnam(sys_get_temp_dir(), 'hot');
    file_put_contents($hot, 'http://localhost:5173');
    Vite::useHotFile($hot);
    ada();

    get('/drawn')->assertOk()->assertSee('data-halogen-shell="app"', escape: false);
    expect(asked())->toBe([]);
    unlink($hot);
});

it('writes the server of every panel with ssr()', function () {
    $french = tempnam(sys_get_temp_dir(), 'fr');
    file_put_contents((string) $french, '{"action.save": "Enregistrer"}');
    drawn();
    drawn('write', fn (Panel $panel) => $panel->domain('write.example.com')->path('/')->translations('fr', (string) $french));
    config(['inertia.ssr.ensure_bundle_exists' => true]);
    Http::fake(['127.0.0.1:13714/render' => Http::response(DRAWN)]);
    ada();
    // Inertia asks no server that has no file.
    get('/drawn')->assertOk()->assertSee('data-halogen-shell="app"', escape: false);
    expect(asked())->toBe([])->and(printed('halogen:doctor'))->toContain("lacks this build's pages");

    expect(printed('halogen:ssr'))->toContain("Wrote the panels' server-side rendering");

    expect(File::get(base_path('bootstrap/ssr/app.js')))->toBe("import { serve } from './halogen.js';\n\nawait serve();\n")
        ->and(File::get(base_path('bootstrap/ssr/halogen.js')))->toBe(File::get(dirname(__DIR__).'/Fixtures/renderer/ssr.js'))
        ->and(array_map(fn (string $url): string => explode('?', $url)[0], array_keys(serverFiles()['messages'])))->toEqualCanonicalizing(['/drawn/lang/en.js', '/drawn/lang/vi.js', '/lang/en.js', '/lang/fr.js', '/lang/vi.js'])
        ->and(printed('halogen:doctor'))->not->toContain("lacks this build's pages")
        ->and(printed('halogen:ssr'))->not->toContain('of its own');

    // A page names its messages and its version as the server knows them.
    foreach (['/drawn', 'http://write.example.com/'] as $at => $url) {
        get($url)->assertOk()->assertSee('Drawn on the server');
        $asked = asked();
        $page = $asked[$at] ?? [];
        $messages = data_get($page, 'props.panel.catalogUrl');
        assert(is_string($messages));
        expect(serverFiles()['messages'][$messages]['layout.direction'])->toBe('ltr')->and(serverFiles()['versions'])->toContain($page['version']);
    }
    unlink((string) $french);
});

it('keeps the server that the application has of its own', function (string $file) {
    drawn();
    $own = "import { render } from './halogen.js';\n";
    File::ensureDirectoryExists(base_path('bootstrap/ssr'));
    File::put(base_path("bootstrap/ssr/{$file}"), $own);

    expect(printed('halogen:ssr'))->toContain('The application has a server of its own')
        ->and(File::get(base_path("bootstrap/ssr/{$file}")))->toBe($own)
        ->and(is_file(base_path('bootstrap/ssr/app.js')))->toBe($file === 'app.js')
        ->and(printed('halogen:doctor'))->not->toContain("lacks this build's pages");
})->with(['app.js', 'ssr.js', 'ssr.mjs']);

it('writes nothing where no panel renders on the server, or two renderers would', function () {
    expect(Artisan::call('halogen:ssr'))->toBe(1)->and(Artisan::output())->toContain('No panel renders on the server');

    drawn();
    drawn('other', fn (Panel $panel) => $panel->renderer(React::class));
    expect(Artisan::call('halogen:ssr'))->toBe(1)->and(Artisan::output())->toContain('different renderers')
        ->and(is_dir(base_path('bootstrap/ssr')))->toBeFalse();
});
