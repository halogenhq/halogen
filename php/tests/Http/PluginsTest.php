<?php

declare(strict_types=1);

use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Ai\OAuthServer;
use Halogen\Api\Api;
use Halogen\AssetModule;
use Halogen\Colors;
use Halogen\Declarations;
use Halogen\Eloquent\Columns;
use Halogen\HookComponent;
use Halogen\Http\AssetModules;
use Halogen\Http\ShownComponents;
use Halogen\InvalidDeclarations;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\RedirectPage;
use Halogen\Schema\RenderHook;
use Halogen\Security\Directive;
use Halogen\Table\Table;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Finder\HelpCenter;
use Halogen\Tests\Fixtures\Lexicon\TermTranslations;
use Halogen\Tests\Fixtures\Plugins\CheckLinkPage;
use Halogen\Tests\Fixtures\Plugins\Redirects;
use Halogen\Tests\Fixtures\Plugins\WebsiteCluster;
use Halogen\Tests\Fixtures\Studio\AboutPage;
use Halogen\Tests\Fixtures\Studio\Rate;
use Halogen\Tests\Fixtures\Studio\RateSource;
use Halogen\Tests\Fixtures\Workshop\MechanicResource;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Fixtures\Workshop\RepairResource;
use Halogen\Tests\PluginTestCase;
use Illuminate\Support\Facades\Artisan;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(PluginTestCase::class);

/**
 * @param  list<Redirects>  $plugins
 * @param  (Closure(Panel): Panel)|null  $host
 */
function plugged(array $plugins, ?Closure $host = null): PanelDefinition
{
    $panel = Panel::make('plugged')->renderer(PlainRenderer::class)->accessFor('open-admin')->plugins($plugins);

    return ($host === null ? $panel : $host($panel))->definition();
}

it('serves what a plugin brings behind the checks of the panel, where the application places it', function () {
    get('/workshop/website/check-link')->assertRedirect('/workshop/login');
    actingAs(user('reader'))->get('/workshop/website/check-link')->assertForbidden();
});

it('draws the page of a plugin', function () {
    expect(actingAs(user('admin'))->get('/workshop/website/check-link')->assertOk()->inertiaPage()['component'] ?? null)->toBe('CheckLink');
});

it("gives a plugin's classes the object of their own panel", function () {
    $other = plugged([new Redirects]);
    app(Panels::class)->add($other);
    PanelResources::build($other, app());
    expect(app(CheckLinkPage::class)->cluster())->toBeNull();

    PanelResources::build(app(Panels::class)->get('workshop'), app());
    expect(app(CheckLinkPage::class)->cluster())->toBe(WebsiteCluster::class);

    PanelResources::build(app(Panels::class)->get('admin'), app());
    expect(app()->bound(Redirects::class))->toBeFalse();
});

it('takes how long a login takes from a plugin, where the panel leaves it', function () {
    expect(plugged([new Redirects(also: fn (Panel $panel) => $panel->timebox(800))])->accounts->timeboxMilliseconds)->toBe(800)
        ->and(plugged([new Redirects])->accounts->timeboxMilliseconds)->toBe(500);
});

it('takes who keeps the translations from a plugin, where the panel leaves it', function () {
    expect(plugged([new Redirects(also: fn (Panel $panel) => $panel->translationDriver(TermTranslations::class))])->languages->driver)->toBe(TermTranslations::class);
});

it('refuses a plugin that another one, the panel or this Halogen cannot stand beside', function (Closure $boot, string $problem) {
    expect($boot)->toThrow(InvalidDeclarations::class, $problem);
})->with([
    'twice' => [fn () => plugged([new Redirects, new Redirects]), 'plugins(): [redirects] is added twice. Add it once.'],
    'no kebab case' => [fn () => plugged([new Redirects('../x')]), "the ID [../x] of Halogen\\Tests\\Fixtures\\Plugins\\Redirects isn't in kebab case"],
    'a later schema' => [fn () => plugged([new Redirects(schema: 2)]), 'was built for version 2 of the schema, and this Halogen draws version 1. Update Halogen'],
    'the way in' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->accessFor('anyone'))]), 'plugins(): [redirects] sets accessFor(), which only the application may.'],
    'who reads without an account' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->guestAccess())]), 'sets guestAccess(), which only the application may.'],
    'the guard' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->guard('api'))]), 'sets guard(), which only the application may.'],
    'the second factor' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->multiFactorAuthentication(MultiFactorAuthentication::make()))]), 'sets multiFactorAuthentication(), which only the application may.'],
    'the passkey login' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->passkeyLogin())]), 'sets passkeyLogin(), which only the application may.'],
    'who reads the log' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->activityLogPageFor('anyone'))]), 'sets activityLogPageFor(), which only the application may.'],
    "the panel's palette" => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->globalSearchDebounce(100))], fn (Panel $panel) => $panel->globalSearchDebounce(200)), 'plugins(): [redirects] sets globalSearchDebounce(), which the panel sets too. Keep one of them.'],
    'how long a login takes' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->timebox(800))], fn (Panel $panel) => $panel->timebox(300)), 'plugins(): [redirects] sets timebox(), which the panel sets too. Keep one of them.'],
    'who keeps the translations' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->translationDriver(TermTranslations::class))], fn (Panel $panel) => $panel->translationDriver(TermTranslations::class)), 'plugins(): [redirects] sets translationDriver(), which the panel sets too. Keep one of them.'],
    'the languages of the records' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->contentLocale('en', 'English'))]), 'sets contentLocale(), which only the application may.'],
    'a policy that refuses nothing' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->contentSecurityPolicyReportOnly())]), 'plugins(): [redirects] sets contentSecurityPolicyReportOnly(), which only the application may.'],
    'who embeds the panel' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->contentSecurityPolicy(Directive::FrameAncestors, ['https://example.com']))]), 'sets contentSecurityPolicy(Directive::FrameAncestors), which only the application may.'],
    'no lock on the session' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->withoutSessionLock())]), 'sets withoutSessionLock(), which only the application may.'],
    'a shorter lock' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->sessionLock(1))]), 'sets sessionLock(), which only the application may.'],
    'a shorter wait' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->sessionLockWait(1))]), 'sets sessionLockWait(), which only the application may.'],
    'a public disk' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->allowPublicFilesDisk())]), 'sets allowPublicFilesDisk(), which only the application may.'],
    'a larger quota' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->maxPendingUploadBytes(PHP_INT_MAX))]), 'sets maxPendingUploadBytes(), which only the application may.'],
    'a history to read' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->withoutHistoryEncryption())]), 'sets withoutHistoryEncryption(), which only the application may.'],
    "the panel's reports" => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->contentSecurityPolicyReportToPanel())], fn (Panel $panel) => $panel->contentSecurityPolicyReportTo('https://reports.example.com')), 'plugins(): [redirects] sets contentSecurityPolicyReportTo(), which the panel sets too.'],
    'account deletion' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->accountDeletionFor('anyone'))]), 'sets accountDeletion(), which only the application may.'],
    "the panel's colors, set after it" => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->colors(Colors::make()))], fn (Panel $panel) => $panel->colors(Colors::make())), 'plugins(): [redirects] sets colors(), which the panel sets too. Keep one of them.'],
    'an MCP server' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->mcp(Mcp::make()))]), 'sets mcp(), which only the application may.'],
    'an API' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->api(Api::make()))]), 'sets api(), which only the application may.'],
    'a login of apps' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->oauth(OAuthServer::make()))]), 'sets oauth(), which only the application may.'],
    'access tokens' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->accessTokens())]), 'sets accessTokens(), which only the application may.'],
    'tokens that live longer' => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->maxTokenLifetime(3650))]), 'sets maxTokenLifetime(), which only the application may.'],
    "another's name" => [fn () => plugged([new Redirects('one', also: fn (Panel $panel) => $panel->brandName('One')), new Redirects('two', also: fn (Panel $panel) => $panel->brandName('Two'))]), 'plugins(): [two] sets brandName(), which [one] sets too. Keep one of them.'],
    "the panel's page after a create" => [fn () => plugged([new Redirects(also: fn (Panel $panel) => $panel->resourceCreatePageRedirect(RedirectPage::Index))], fn (Panel $panel) => $panel->resourceCreatePageRedirect(RedirectPage::View)), 'plugins(): [redirects] sets resourceCreatePageRedirect(), which the panel sets too. Keep one of them.'],
    "another's page after a save" => [fn () => plugged([new Redirects('one', also: fn (Panel $panel) => $panel->resourceEditPageRedirect(RedirectPage::Index)), new Redirects('two', also: fn (Panel $panel) => $panel->resourceEditPageRedirect(RedirectPage::View))]), 'plugins(): [two] sets resourceEditPageRedirect(), which [one] sets too. Keep one of them.'],
]);

it('lets a plugin set what the panel leaves, and the panel change its mind', function () {
    $definition = plugged([new Redirects(also: fn (Panel $panel) => $panel->brandName('Redirects'))], fn (Panel $panel) => $panel->locale('en')->locale('vi'));

    expect($definition->brandName)->toBe('Redirects')->and($definition->languages->locale)->toBe('vi');
});

it('adds what a plugin extends to what the panel has', function () {
    $extend = fn (Panel $panel): Panel => $panel->stylesheet('/build/print.css')->renderHooks([HookComponent::make(RenderHook::BodyEnd, 'LinkField')])
        ->routes(fn () => null)->authenticatedRoutes(fn () => null)->onBoot(fn () => null)->globalSearchProviders([HelpCenter::class]);
    $definition = plugged([new Redirects('one', also: $extend), new Redirects('two', also: $extend)], $extend);

    expect(array_map(count(...), [$definition->extensions->stylesheets, $definition->extensions->hooks, $definition->extensions->routes, $definition->extensions->authenticatedRoutes, $definition->extensions->boot, $definition->globalSearch->providers]))->toBe([3, 3, 3, 3, 3, 3]);
});

it("prunes a plugin's part with the panel's, and the rest when one fails", function () {
    $keep = fn (Panel $panel): Panel => $panel->onPrune('broken links', fn (): int => 3);
    app(Panels::class)->add(plugged([
        new Redirects('one', also: fn (Panel $panel) => $panel->onPrune('stale checks', fn () => throw new RuntimeException('The table is locked.'))),
        new Redirects('two', also: $keep),
    ]));

    expect(Artisan::call('halogen:prune'))->toBe(1)
        ->and(Artisan::output())->toContain("The stale checks of the [plugged] panel couldn't be deleted", 'Deleted 3 broken links of the [plugged] panel.');
});

it("adds a plugin's sources to the panel's policy", function () {
    $policy = plugged([new Redirects(also: fn (Panel $panel) => $panel->contentSecurityPolicy(Directive::ImgSrc, ['https://tiles.example.com']))], fn (Panel $panel) => $panel->contentSecurityPolicy(Directive::ImgSrc, ['https://cdn.example.com']))->security->contentSecurityPolicy;

    expect($policy->header('n'))->toContain("img-src 'self' data: blob: https://tiles.example.com https://cdn.example.com;");
});

it("loads what a plugin brings under the panel's policy, from a CDN too", function (?string $cdn) {
    config(['app.asset_url' => $cdn]);
    app('url')->useAssetOrigin($cdn);
    $page = actingAs(user('admin'))->get('/workshop/website/check-link')->assertOk();
    $content = (string) $page->getContent();
    $policy = (string) $page->headers->get('Content-Security-Policy');
    preg_match("/'nonce-([^']+)'/", $policy, $nonce);
    $held = $nonce[1] ?? '';
    preg_match_all('/<(?:script|style)\b[^>]*>|<link rel="modulepreload"[^>]*>/', $content, $run);
    preg_match_all('/<link rel="stylesheet" href="([^"]+)"/', $content, $sheets);
    $origin = $cdn ?? 'http://localhost';

    expect($run[0])->not->toBeEmpty()->and(array_filter($run[0], fn (string $tag): bool => ! str_contains($tag, 'type="application/json"') && ! str_contains($tag, "nonce=\"{$held}\"")))->toBe([])
        ->and($sheets[1])->toContain("{$origin}/vendor/redirects/redirects.css?id=".hash_file('xxh64', dirname(__DIR__).'/Fixtures/Plugins/dist/redirects.css'))
        ->and(array_filter($sheets[1], fn (string $url): bool => ! str_starts_with($url, '/') && ! str_starts_with($url, "{$origin}/")))->toBe([]);
    if ($cdn !== null) {
        foreach (['style-src', 'style-src-elem', 'font-src', 'img-src'] as $directive) {
            expect($policy)->toMatch("~(?:^|; ){$directive} [^;]*".preg_quote($cdn).'(?: |;|$)~');
        }
    }
})->with([null, 'https://cdn.example.com']);

it("loads a plugin's module with the render hooks of the page", function () {
    $shown = fn (array $hook, string $page = 'Halogen/Resources/Edit', string $slug = 'users'): bool => (new ShownComponents($page, ['panel' => ['renderHooks' => [['component' => 'LinkField', ...$hook]]], 'resource' => ['slug' => $slug]]))
        ->needs(AssetModule::embedded('redirects', __DIR__, 'redirects.js')->components(['LinkField']));

    expect($shown([]))->toBeTrue()
        ->and($shown(['pages' => ['Halogen/Resources/Edit'], 'resources' => ['users']]))->toBeTrue()
        ->and($shown(['pages' => ['Halogen/Resources/Index']]))->toBeFalse()
        ->and($shown(['resources' => ['posts']]))->toBeFalse();
});

it("loads a plugin's module with the pages that show it, at its content's URL", function () {
    $url = fn (string $file): string => "http://localhost/vendor/redirects/{$file}?id=".hash_file('xxh64', dirname(__DIR__)."/Fixtures/Plugins/dist/{$file}");
    actingAs(user('admin'));
    $list = get('/workshop/users')->assertOk();
    $page = get('/workshop/website/check-link')->assertOk();

    expect($list->inertiaProps('panel.assetModules'))->toBe([['url' => $url('redirects.js'), 'components' => ['LinkField'], 'pages' => ['CheckLink'], 'stylesheets' => [$url('redirects.css')]]])
        ->and($list->getContent())->toContain('<meta name="halogen-module-stylesheets" content="">')
        ->and(str_contains((string) $list->getContent(), 'href="http://localhost/vendor/redirects/'))->toBeFalse()
        ->and($page->getContent())->toContain('<link rel="modulepreload" href="'.$url('redirects.js').'"', '<link rel="modulepreload" href="'.$url('assets/shared.js').'"', '<link rel="stylesheet" href="'.$url('redirects.css').'">');

    preg_match('~<script type="importmap" data-cfasync="false" nonce="[^"]+">(.+?)</script>~', (string) $page->getContent(), $map);
    expect(((array) json_decode($map[1] ?? '', true))['imports'] ?? [])->toHaveKey('http://localhost/vendor/redirects/assets/shared.js', $url('assets/shared.js'));
});

it("serves a plugin's WebAssembly as what the browser compiles while it loads", function () {
    get('/vendor/redirects/reader.wasm')->assertOk()->assertHeader('Content-Type', 'application/wasm')->assertContent("\0asm\1\0\0\0");
});

it("links the themes, then the plugins' stylesheets, then the panel's own", function () {
    actingAs(user('admin'));
    preg_match_all('~halogen-plain/app\.css|soft/theme\.css|redirects\.css|halogen-module-stylesheets|build/print\.css~', strstr((string) get('/workshop/website/check-link')->assertOk()->getContent(), '<style', true) ?: '', $order);

    expect($order[0])->toBe(['halogen-plain/app.css', 'soft/theme.css', 'redirects.css', 'halogen-module-stylesheets', 'build/print.css']);
});

it('serves the built files of a package, and nothing else of the disk', function () {
    $hash = hash_file('xxh64', dirname(__DIR__).'/Fixtures/Plugins/dist/redirects.js');

    expect(get("/vendor/redirects/redirects.js?id={$hash}")->assertOk()->assertHeader('Content-Type', 'text/javascript; charset=utf-8')->headers->get('Cache-Control'))->toContain('immutable')
        ->and(get('/vendor/redirects/redirects.js?id=other')->assertOk()->headers->get('Cache-Control'))->toContain('no-cache')
        ->and(get('/vendor/soft/fonts/soft.woff2')->assertOk()->headers->getCookies())->toBe([]);
    foreach (['notes.txt', '../Redirects.php', '..%2FRedirects.php', '%2e%2e/theme/theme.css', 'gone.js', 'gone%00.js', 'assets', ''] as $file) {
        get("/vendor/redirects/{$file}")->assertNotFound();
    }
    get('/vendor/another/redirects.js')->assertNotFound();
});

it("leaves Halogen's names to Halogen", function (string $namespace) {
    expect(fn () => AssetModule::embedded($namespace, __DIR__, 'a.js'))->toThrow(InvalidArgumentException::class);
})->with(['halogen', 'halogen-react', '../redirects', 'Redirects', '']);

it('lists what keeps a module of a plugin from loading', function () {
    $dist = dirname(__DIR__).'/Fixtures/Plugins/dist';
    $modules = new AssetModules(plugged([new Redirects(also: fn (Panel $panel) => $panel->assetModules([
        AssetModule::embedded('redirects', $dist, 'redirects.js'),
        AssetModule::embedded('redirects', $dist, '../Redirects.php')->schema(2),
    ]))], fn (Panel $panel) => $panel->assetModules([AssetModule::embedded('own', $dist, 'redirects.js')->renderer('vue')])));

    expect($modules->problems())->toBe([
        "assetModules(): [/vendor/redirects/redirects.js] of the plugin [redirects] doesn't say which version of the schema it was built for. Call schema(1).",
        "assetModules(): [/vendor/redirects/../Redirects.php] isn't a file that [{$dist}] serves. Ship the build with the package.",
        'assetModules(): [/vendor/redirects/../Redirects.php] was built for version 2 of the schema, and this Halogen draws version 1. Build it again.',
        'assetModules(): [/vendor/own/redirects.js] is written for the renderer [vue], and [plain] draws the panel.',
    ]);
});

it("runs a plugin's custom elements only where it has no module for the renderer", function () {
    $dist = dirname(__DIR__).'/Fixtures/Plugins/dist';
    $urls = fn (string $renderer): array => array_map(fn ($module): string => strtok($module->url, '?') ?: '', (new AssetModules(plugged([new Redirects(also: fn (Panel $panel) => $panel->assetModules([
        AssetModule::embedded('redirects', $dist, 'redirects.js')->schema(1),
        AssetModule::embedded('redirects', $dist, 'redirects-plain.js')->renderer($renderer)->schema(1),
    ]))])))->schemas());

    expect($urls('plain'))->toBe(['http://localhost/vendor/redirects/redirects-plain.js'])->and($urls('react'))->toBe(['http://localhost/vendor/redirects/redirects.js']);
});

it('checks the lists and the sources that a plugin brings', function () {
    $started = function (Closure $also): string {
        $panel = plugged([new Redirects(also: $also)]);
        try {
            app(Declarations::class)->check(PanelResources::build($panel, app()));
        } catch (InvalidDeclarations $invalid) {
            return $invalid->getMessage();
        }

        return '';
    };
    [$repair, $rate] = [new Columns(Repair::class), new Columns(Rate::class)];
    RepairResource::$table = fn (): Table => Table::make([TextInputColumn::make($repair->fee)])->cursorPaginate()->reorderable($repair->position);
    RateSource::$table = fn (): Table => Table::make([TextInputColumn::make($rate->service)]);

    expect($started(fn (Panel $panel) => $panel->resources([RepairResource::class, MechanicResource::class])))->toContain(RepairResource::class.'::table(): reorderable() shows every record on one page. Drop the pages by cursor.')
        ->and($started(fn (Panel $panel) => $panel->pages([AboutPage::class])))->toContain(RateSource::class);
})->after(fn () => RateSource::$table = null);
