<?php

declare(strict_types=1);

use Halogen\HookComponent;
use Halogen\Http\AssetModules;
use Halogen\Http\PanelStylesheets;
use Halogen\Http\RenderHooks;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Schema\RenderHook;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Studio\AnnexPanelProvider;
use Halogen\Tests\Fixtures\Studio\StoryResource;
use Halogen\Tests\StudioTestCase;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Session;
use PHPUnit\Framework\AssertionFailedError;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(StudioTestCase::class);

beforeEach(fn () => app()->register(AnnexPanelProvider::class));

/** @return array<string, mixed> */
function hookProps(string $path, string $component = 'Halogen/Resources/Edit', string $prop = 'renderHookProps'): array
{
    $version = data_get(get($path)->inertiaPage(), 'version');

    /** @var array<string, mixed> */
    return get($path, [
        'X-Inertia' => 'true', 'X-Inertia-Version' => is_string($version) ? $version : '', 'X-Inertia-Partial-Component' => $component, 'X-Inertia-Partial-Data' => $prop,
    ])->json("props.{$prop}") ?? [];
}

it('shows a guest what the public places hold for everyone', function () {
    $page = get('/annex/login')->assertOk();
    expect(data_get(wire($page->inertiaPage()), 'props.panel.renderHooks'))->toEqual([['hook' => 'loginFormAfter', 'component' => 'Help', 'props' => ['email' => 'desk@example.com']]])
        ->and(hookProps('/annex/login', 'Halogen/Auth/Login'))->toBe([]);
});

it("names the components that a member's layout renders, and computes their props for the page", function () {
    article()->forceFill(['title' => 'Bridges'])->save();
    $id = Post::query()->sole()->id;
    actingAs($editor = user('editor'));
    $page = get("/annex/stories/{$id}/edit")->assertOk();
    propsOf($page, 'ResourcesEditProps');

    expect($page->inertiaProps('panel.renderHooks'))->toEqual([
        ['hook' => 'loginFormAfter', 'component' => 'Help', 'props' => ['email' => 'desk@example.com']],
        ['hook' => 'sidebarNavEnd', 'component' => 'Deadlines', 'props' => []],
        ['hook' => 'pageHeaderHeadingAfter', 'component' => 'Links', 'props' => null, 'propsKey' => '3', 'pages' => ['Halogen/Resources/Edit'], 'resources' => ['stories']],
        ['hook' => 'bodyEnd', 'component' => 'Links', 'props' => null, 'propsKey' => '4'],
    ])->and($page->inertiaPage())->not->toHaveKey('props.renderHookProps')
        ->and($page->inertiaProps('pageHookProps'))->toEqual(['3' => ['for' => $editor->name, 'story' => 'Bridges']])
        ->and(wire(get('/annex/stories')->inertiaPage()))->toHaveKey('props.pageHookProps', [])
        ->and(hookProps("/annex/stories/{$id}/edit"))->toEqual(['4' => ['resource' => StoryResource::class, 'record' => $id]])
        ->and(hookProps('/annex/stories', 'Halogen/Resources/Index'))->toEqual(['4' => ['resource' => StoryResource::class, 'record' => null]])
        ->and(hookProps('/annex/site/settings', 'Halogen/Pages/Show'))->toEqual(['4' => ['resource' => null, 'record' => null]]);
});

it('gives a component no record that its page refuses', function () {
    $id = article()->id;
    actingAs(user('editor'));
    foreach (["/annex/stories/{$id}9/edit", '/annex/stories/none/edit'] as $path) {
        expect(data_get(hookProps($path, 'Halogen/Error'), '4.record'))->toBeNull();
    }
    Gate::before(fn (User $user, string $ability): ?bool => in_array($ability, ['view', 'update'], true) ? false : null);
    expect(data_get(hookProps("/annex/stories/{$id}/edit", 'Halogen/Error'), '4.record'))->toBeNull();
});

it("links the panel's own stylesheet last", function () {
    $html = (string) get('/annex/login')->getContent();
    $url = 'http://localhost/build/print.css?id='.hash_file('xxh64', public_path('build/print.css'));
    expect(substr_count($html, $url))->toBe(1)->and(strpos($html, $url))->toBeGreaterThan((int) strpos($html, '/build/studio/extensions.css'));

    $problems = fn (Panel $panel): array => (new PanelStylesheets($panel->definition()))->problems();
    $panel = Panel::make('press')->renderer(PlainRenderer::class)->accessFor('open-admin');
    expect($problems($panel->stylesheet('/build/print.css')))->toBe([])
        ->and($problems($panel->stylesheet('https://styles.example.org/print.css')->stylesheet('/../private.css')->stylesheet('/build/missing.css')))->toBe([
            "stylesheet(): [https://styles.example.org/print.css] is no stylesheet of the public directory, such as `/build/print.css`. The panel's policy loads none from another site.",
            "stylesheet(): [/../private.css] is no stylesheet of the public directory, such as `/build/print.css`. The panel's policy loads none from another site.",
            "stylesheet(): [/build/missing.css] isn't in the public directory. Build it first.",
        ]);
});

it("runs the application's routes on the panel's own stack", function () {
    expect(route('halogen.annex.status', absolute: false))->toBe('/annex/status')->and(route('halogen.annex.calendar', absolute: false))->toBe('/annex/stories/calendar');
    $answer = postJson('/annex/status')->assertOk()->assertExactJson(['open' => true, 'member' => false]);
    expect($answer->headers->has('Content-Security-Policy'))->toBeTrue();
    get('/annex/stories/calendar')->assertRedirect('/annex/login');
    getJson('/annex/stories/calendar')->assertUnauthorized();
    actingAs(user('reader', 'grace@example.com'));
    get('/annex/stories/calendar')->assertForbidden();
    Session::invalidate();
    actingAs($editor = user('editor'));
    get('/annex/stories/calendar')->assertOk()->assertExactJson(['for' => $editor->id]);
    app()->detectEnvironment(fn (): string => 'production');
    post('/annex/status')->assertForbidden()->assertHeader('X-CSRF-Error');
    // The database's rollback asks before it runs in production.
    app()->detectEnvironment(fn (): string => 'testing');
});

it('tells the application of the panel once it boots', function () {
    expect(config('studio.annex'))->toBe(['annex', [StoryResource::class], true]);
});

it('tells a plugin the address and the languages of its panel', function () {
    $info = fn (Panel $panel): PanelInfo => $panel->renderer(PlainRenderer::class)->accessFor('open-admin')->definition()->info();

    expect($info(Panel::make('press')->domain('press.example')->locale('pt_BR')->contentLocale('pt_BR', 'Portuguese')))
        ->toMatchObject(['domain' => 'press.example', 'locale' => 'pt-BR', 'locales' => ['en', 'vi', 'pt-BR'], 'contentLocales' => ['pt-BR' => 'Portuguese']])
        ->and($info(Panel::make('press')))->toMatchObject(['domain' => null, 'locale' => 'en', 'locales' => ['en', 'vi']]);
});

it('reports a component that the panel can\'t render', function () {
    $panel = Panel::make('press')->renderer(PlainRenderer::class)->accessFor('open-admin')
        ->renderHooks([HookComponent::make(RenderHook::BodyEnd, 'Clock')->props(['at' => NAN])->visibleFor('see-clock')])->definition();

    expect(RenderHooks::problems($panel, new AssetModules($panel)))->toBe([
        "renderHooks(): [Clock] at [bodyEnd] is a component that no module of assetModules() lists: register it in one, and name it in the module's components().",
        'renderHooks(): [Clock] at [bodyEnd] asks for the ability [see-clock], which no gate has. Define it with `Gate::define()`.',
        "renderHooks(): [Clock] at [bodyEnd] has props that JSON can't hold: Inf and NaN cannot be JSON encoded.",
    ]);
});

it('checks what a component receives on a page against its schema', function () {
    /** @var StudioTestCase $this */
    $id = article()->id;
    actingAs(user('editor'));
    $schema = tempnam(sys_get_temp_dir(), 'links');
    File::put($schema, (string) json_encode(['type' => 'object', 'properties' => ['for' => ['type' => 'string']]]));
    $panel = $this->panel('annex');

    expect($panel->assertRenderHookProps('Links', $schema, "stories/{$id}/edit"))->toHaveKey('story', 'Rust in production')
        ->and(fn () => $panel->assertRenderHookProps('Help', $schema))->toThrow(AssertionFailedError::class, 'no hook of [Help] with propsUsing()');
    File::put($schema, (string) json_encode(['type' => 'object', 'additionalProperties' => false]));
    expect(fn () => $panel->assertRenderHookProps('Links', $schema, "stories/{$id}/edit"))->toThrow(AssertionFailedError::class, 'refuses the props of [Links]');
});
