<?php

declare(strict_types=1);

use Halogen\Panel;
use Halogen\Panels;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Admin\HandleInertiaRequests;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\PanelTestCase;
use Illuminate\Contracts\Http\Kernel;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\URL;
use Inertia\Inertia;

use function Pest\Laravel\get;
use function Pest\Laravel\withUnencryptedCookies;

uses(PanelTestCase::class);

it('draws the login page from the contract', function () {
    $page = pageOf(get('/admin/login')->assertOk());
    assert(isset($page->component, $page->props, $page->url, $page->version) && $page->props instanceof stdClass);

    expect($page->component)->toBe('Halogen/Auth/Login')
        ->and($page->url)->toBe('/admin/login')
        ->and($page->version)->toBe(version())
        ->and($page->props->panel)->toHaveProperties(['brandName' => 'The Forge', 'path' => '/admin', 'locale' => 'en'])
        ->and($page->props->errors)->toEqual(new stdClass);
    // Inertia's own, which the contract leaves to it.
    unset($page->props->errors);
    expect(Contract::problems('contract/v1/pages.schema.json#/$defs/AuthLoginProps', $page->props))->toBe([]);
});

it('loads the bundle, the page and the messages first, and the other pages once idle', function () {
    $html = (string) get('/admin/login')->getContent();
    $links = function (string $rel) use ($html): array {
        preg_match_all('/<link rel="'.$rel.'"[^>]* href="([^"?]+)/', $html, $found);

        return $found[1];
    };
    $file = fn (string $name): string => "/vendor/halogen-plain/{$name}";

    expect($links('stylesheet'))->toBe([$file('fonts.css'), $file('app.css')])
        ->and($links('modulepreload'))->toBe(['/admin/lang/en.js', $file('assets/shell-A1.js'), $file('assets/Login-B2.js'), $file('assets/form-C3.js')])
        ->and($links('prefetch'))->toBe([$file('assets/Index-D4.js')]);
});

it("sends a strict policy with a nonce of the response's own, which the page's tags carry", function () {
    $nonces = [];
    foreach ([1, 2] as $visit) {
        $response = get('/admin/login');
        $policy = (string) $response->headers->get('Content-Security-Policy');
        expect($policy)->toMatch("/script-src 'nonce-([A-Za-z0-9]{40})' 'strict-dynamic';/");
        expect(str_contains($policy, 'unsafe-eval'))->toBeFalse();
        preg_match("/'nonce-(\w+)'/", $policy, $found);
        $nonces[] = $nonce = $found[1] ?? '';

        preg_match_all('/<(?:script(?! data-page)|link rel="(?:modulepreload|prefetch)")[^>]*>/', (string) $response->getContent(), $tags);
        expect(count($tags[0]))->toBeGreaterThan(3)
            ->and(array_filter($tags[0], fn (string $tag): bool => ! str_contains($tag, " nonce=\"{$nonce}\"")))->toBe([])
            ->and((string) $response->getContent())->toContain('<script type="module" data-cfasync="false" src="');
    }

    expect($nonces[0] === $nonces[1])->toBeFalse();
});

it("names its own files without the address of the request, or at the application's own asset URL", function (string $root, ?string $assets, string $origin) {
    URL::forceRootUrl($root);
    URL::useAssetOrigin($assets);
    $html = (string) get('http://localhost/admin/login')->getContent();

    preg_match_all('~(?:href|src)="([^"]*/vendor/[^"]*)"~', $html, $files);
    expect($files[1])->not->toBeEmpty()
        ->and(array_filter($files[1], fn (string $url): bool => ! str_starts_with($url, "{$origin}/vendor/halogen-plain/")))->toBe([]);
})->with([
    'behind a proxy that it does not trust' => ['http://admin.example.com', null, ''],
    'under a path' => ['http://example.com/app', null, '/app'],
    'on its CDN' => ['https://admin.example.com', 'https://cdn.example.com/build', 'https://cdn.example.com/build'],
    'at the address that the proxy has' => ['http://admin.example.com', 'https://admin.example.com', 'https://admin.example.com'],
]);

it("allows the stylesheets and the fonts of the CDN that serves the application's assets", function () {
    config(['app.asset_url' => 'https://cdn.example.com/build']);
    app('url')->useAssetOrigin('https://cdn.example.com/build');

    expect(get('/admin/login')->headers->get('Content-Security-Policy'))
        ->toMatch('/style-src-elem [^;]* https:\/\/cdn\.example\.com;/')
        ->toMatch("/font-src 'self' https:\/\/cdn\.example\.com;/");
});

it("answers a visit whatever the host's own Inertia middleware is", function () {
    Route::middleware('web')->get('/host', fn () => inertia('Host'));
    app(Kernel::class)->appendMiddlewareToGroup('web', HandleInertiaRequests::class);
    $visit = fn (string $path, string $version) => get($path, ['X-Inertia' => 'true', 'X-Inertia-Version' => $version]);

    $visit('/admin/login', version())->assertOk()->assertHeader('X-Inertia', 'true')->assertJsonMissingPath('props.host');
    $visit('/host', 'the-hosts-version')->assertOk()->assertJsonPath('props.host', true);
    $visit('/admin/login', version())->assertOk();
    $visit('/admin/login', 'the-hosts-version')->assertConflict()->assertHeader('X-Inertia-Location', 'http://localhost/admin/login');
});

it("leaves the host's server rendering and page files to its own pages", function () {
    config(['inertia.ssr.ensure_bundle_exists' => false, 'inertia.ssr.throw_on_error' => true, 'inertia.pages.ensure_pages_exist' => true]);

    get('/admin/login')->assertOk();
});

it("leaves the host's Inertia to its next page", function () {
    Inertia::version('of-the-site');
    $page = fn (): string => (string) Inertia::render('Site', [])->toResponse(Request::create('/', server: ['HTTP_X_INERTIA' => 'true']))->getContent();
    $before = $page();
    get('/admin/login')->assertOk();

    expect($page())->toBe($before);
});

it('paints the theme that the browser asks for', function (array $cookies, array $headers, string $class, string $mode) {
    withUnencryptedCookies($cookies)->get('/admin/login', $headers)
        ->assertSee("<html lang=\"en\" dir=\"ltr\" class=\"{$class}\" data-appearance=\"{$mode}\">", escape: false)
        ->assertHeader('Accept-CH', 'Sec-CH-Prefers-Color-Scheme');
})->with([
    'no choice' => [[], [], 'h-full', 'system'],
    'dark' => [['appearance' => 'dark'], [], 'h-full dark', 'dark'],
    'light on a dark system' => [['appearance' => 'light'], ['Sec-CH-Prefers-Color-Scheme' => '"dark"'], 'h-full', 'light'],
    'a dark system' => [[], ['Sec-CH-Prefers-Color-Scheme' => '"dark"'], 'h-full dark', 'system'],
    'a dark system by its cookie' => [['prefers_color_scheme' => 'dark'], [], 'h-full dark', 'system'],
    'no such theme' => [['appearance' => 'x" onload="'], [], 'h-full', 'system'],
]);

it('serves the bundle compressed, tagged and kept', function () {
    $css = '/vendor/halogen-plain/app.css';
    $plain = get($css)->assertOk()->assertHeader('Content-Type', 'text/css; charset=utf-8')->assertHeaderMissing('Content-Encoding');
    $tag = (string) $plain->headers->get('ETag');

    expect($plain->getContent())->toBe("body{color:red}\n")
        ->and(get($css, ['Accept-Encoding' => 'gzip, br'])->assertHeader('Content-Encoding', 'br')->getContent())->toBe('compressed')
        ->and(gzdecode((string) get($css, ['Accept-Encoding' => 'br;q=0, gzip'])->assertHeader('Content-Encoding', 'gzip')->getContent()))->toBe("body{color:red}\n");
    foreach (['br', 'gzip', 'identity'] as $encoding) {
        get($css, ['Accept-Encoding' => $encoding, 'If-None-Match' => $tag])->assertStatus(304)
            ->assertHeader('Vary', 'Accept-Encoding')->assertHeaderMissing('Content-Encoding')->assertHeaderMissing('Content-Type');
    }

    $keeps = fn (string $path): bool => str_contains((string) get($path)->headers->get('Cache-Control'), 'immutable');
    expect($keeps($css))->toBeFalse()
        ->and($keeps("{$css}?id=0000000000000000"))->toBeFalse()
        ->and($keeps("{$css}?id=".trim($tag, 'W/"')))->toBeTrue()
        ->and($keeps('/vendor/halogen-plain/assets/shell-A1.js'))->toBeTrue();
});

it('compresses its pages, unless the application is debugged', function () {
    $page = get('/admin/login', ['Accept-Encoding' => 'gzip'])->assertOk()->assertHeader('Content-Encoding', 'gzip');
    expect(gzdecode((string) $page->getContent()))->toContain('<html lang="en"');

    config(['app.debug' => true]);
    get('/admin/login', ['Accept-Encoding' => 'gzip'])->assertOk()->assertHeaderMissing('Content-Encoding')->assertSee('<html lang="en"', escape: false);
});

it('has Vapor encode what it compresses', function (string $path) {
    $header = 'X-Vapor-Base64-Encode';
    get($path, ['Accept-Encoding' => 'gzip'])->assertHeader('Content-Encoding', 'gzip')->assertHeaderMissing($header);
    $_ENV['VAPOR_SSM_PATH'] = '/shop-production';
    try {
        get($path, ['Accept-Encoding' => 'gzip'])->assertHeader('Content-Encoding', 'gzip')->assertHeader($header, 'True');
        get($path)->assertHeaderMissing('Content-Encoding')->assertHeaderMissing($header);
    } finally {
        unset($_ENV['VAPOR_SSM_PATH']);
    }
})->with(['/admin/login', '/admin/lang/vi.js']);

it("serves nothing but the bundle's files", function (string $file) {
    get("/vendor/halogen-plain/{$file}")->assertNotFound();
})->with(['missing.css', 'app.css.br', 'assets', '', '../Models/Post.php', '../../../composer.json', '%2e%2e/%2e%2e/%2e%2e/composer.json', "app.css\0.js"]);

it('serves the messages of a locale as a module, without a session', function () {
    $module = get('/admin/lang/vi.js')->assertOk()->assertHeader('Content-Type', 'text/javascript; charset=utf-8')->assertHeaderMissing('Set-Cookie');
    $messages = substr((string) $module->getContent(), strlen('export default '), -2);

    expect(json_decode($messages))->toEqual(json_decode((string) file_get_contents(Contract::root().'/packages/core/lang/vi.json')));
    get('/admin/lang/fr.js')->assertNotFound();
    get('/admin/lang/vi.json')->assertNotFound();
    get('/admin/lang/..%2Flang%2Fvi.js')->assertRedirect('/admin/login');
});

it('speaks the locale of the application, or English', function (string $locale, string $page) {
    app()->setLocale($locale);

    get('/admin/login')->assertSee("<html lang=\"{$page}\"", escape: false)->assertSee("/admin/lang/{$page}.js?id=", escape: false);
})->with([['vi', 'vi'], ['vi_VN', 'vi'], ['fr', 'en']]);

it('publishes the bundle where the page looks for it', function () {
    $published = public_path('vendor/halogen-plain');
    try {
        Artisan::call('vendor:publish', ['--tag' => 'laravel-assets']);

        expect(File::get("{$published}/app.css"))->toBe("body{color:red}\n");
        get('/admin/login')->assertSee('"/vendor/halogen-plain/app.css', escape: false);
    } finally {
        File::deleteDirectory($published);
    }
});

it('refuses a panel that it can not serve', function (Closure $panel, string $problem) {
    expect($panel)->toThrow(Exception::class, $problem);
})->with([
    'an ID in another case' => [fn () => Panel::make('Admin'), "isn't in kebab case"],
    'no renderer' => [fn () => Panel::make('admin')->definition(), 'has no renderer'],
    'no rule of whom it lets in' => [fn () => Panel::make('admin')->renderer(PlainRenderer::class)->definition(), 'lets nobody in'],
    'no login that may fail' => [fn () => Panel::make('admin')->loginRateLimit(0), 'at least one login'],
    'an ID that is taken' => [fn () => app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->definition()), 'Two panels'],
]);
