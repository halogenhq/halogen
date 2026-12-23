<?php

declare(strict_types=1);
use App\Enums\Role;
use Halogen\React\React;
use Tests\TestCase;
use Themes\Forge\ForgeTheme;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

it("greets staff in the magazine's colors and house style", function () {
    $html = (string) get('/admin/login')->assertOk()->getContent();

    expect($html)->toContain(
        '<link rel="icon" href="/favicon.ico">',
        '<link rel="apple-touch-icon" href="/apple-touch-icon.png">',
        '<link rel="manifest" href="/admin/manifest.webmanifest">',
        '<meta name="theme-color" content="#fafaf9" data-light="#fafaf9" data-dark="#10110f">',
    )
        ->and(str_contains($html, '/vendor/halogen-react/app.css'))->toBeFalse()
        ->and((int) strpos($html, '/build/halogen/theme.css?id='))->toBeGreaterThan(0)->toBeLessThan((int) strpos($html, '/vendor/forge-theme/theme.css?id='));
    get('/vendor/forge-theme/theme.css')->assertOk()->assertHeader('Content-Type', 'text/css; charset=utf-8');
});

it('keeps the house style to the theme contract', function () {
    TestCase::assertThemeConforms(ForgeTheme::make(), React::class);
});

it("tells the portal from the staff's panel by its blue", function () {
    expect(get('/write/register')->assertOk()->getContent())->toContain('<style', ':root{--primary:#1447e6;', '/vendor/forge-theme/theme.css?id=')
        ->and(str_contains((string) get('/admin/login')->getContent(), ':root{--primary:'))->toBeFalse();
});

it('pins the panel to a phone under its own name', function () {
    get('/admin/manifest.webmanifest')->assertOk()->assertJson(['name' => 'The Forge', 'start_url' => '/admin', 'icons' => [['src' => '/apple-touch-icon.png', 'sizes' => '180x180']]]);
});

it('says that the public deployment is the demo', function () {
    app()->detectEnvironment(fn (): string => 'production');

    expect(get('/admin/login')->inertiaProps('panel.environment'))->toBe(['color' => 'info', 'label' => 'Demo']);
});

it('leads home by the anvil', function () {
    actingAs(persona(Role::Editor));

    expect(get('/admin/forge')->inertiaProps('panel.icons'))->toBe(['dashboardNavigationItem' => 'anvil']);
});

it('gives the lists of posts and meetups the whole window', function () {
    actingAs(persona(Role::Editor));

    expect(get('/admin/forge/posts')->inertiaProps('resource.maxContentWidth'))->toBe('full')
        ->and(get('/admin/forge/meetups')->inertiaProps('resource.maxContentWidth'))->toBe('full');
});
