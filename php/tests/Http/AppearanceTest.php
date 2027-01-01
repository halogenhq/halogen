<?php

declare(strict_types=1);

use Halogen\Appearance\ThemeCheck;
use Halogen\AssetModule;
use Halogen\Colors;
use Halogen\Declarations;
use Halogen\EnvironmentIndicator;
use Halogen\Font;
use Halogen\Http\Appearance;
use Halogen\Icons\IconSet;
use Halogen\InvalidDeclarations;
use Halogen\Panel;
use Halogen\Schema\Color;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\IconAlias;
use Halogen\Schema\ThemeMode;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Plugins\TealResource;
use Halogen\Tests\PluginTestCase;
use Halogen\Theme;
use Halogen\ThemeColor;
use Illuminate\Support\Facades\File;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\withUnencryptedCookie;

uses(PluginTestCase::class);

function look(): Panel
{
    return Panel::make('look')->renderer(PlainRenderer::class)->accessFor('open-admin');
}

it('paints the look of the panel into its first page', function () {
    actingAs(user('admin'));
    $page = get('/workshop')->assertOk();
    $html = (string) $page->getContent();
    $props = (array) $page->inertiaProps('panel');

    expect($html)->toContain(
        '<link rel="icon" href="/favicon.svg?v=&quot;2&quot;">',
        '<link rel="apple-touch-icon" href="/touch.png">',
        '<link rel="manifest" href="/workshop/manifest.webmanifest">',
        '<meta name="theme-color" content="#10110f" data-light="#fafaf9" data-dark="#10110f">',
        '<link rel="stylesheet" href="/fonts/lexend.css">',
        ':root{--font-sans:"Lexend", ui-sans-serif, system-ui, sans-serif;--primary:#1447e6;',
        '.custom-color-teal{--tone:var(--custom-teal);',
        '<link rel="stylesheet" href="http://localhost/vendor/soft/theme.css?id=',
    )
        ->and(substr_count($html, '<link rel="icon"'))->toBe(1)
        ->and((int) strpos($html, 'vendor/halogen-plain/app.css'))->toBeLessThan((int) strpos($html, 'vendor/soft/theme.css'))
        ->and((int) strpos($html, 'vendor/soft/theme.css'))->toBeLessThan((int) strpos($html, '<style'))
        ->and($props)->toMatchArray([
            'brandLogo' => '/logo.svg', 'darkModeBrandLogo' => '/logo-dark.svg', 'brandLogoHeight' => '1.75rem', 'brandLogoCollapsed' => '/mark.svg',
            'density' => 'compact', 'simplePageMaxContentWidth' => 'lg',
            'environment' => ['color' => 'custom:teal', 'label' => 'testing'],
        ])
        ->and($props['icons'] ?? null)->toBe(['dashboardNavigationItem' => 'custom:shop-mark', 'userMenuLogoutButton' => 'custom:shop-sneaky', 'tablesSearchField' => 'binoculars'])
        // A drawing holds shapes alone.
        ->and(array_keys((array) ($props['iconNodes'] ?? [])))->toBe(['custom:shop-mark', 'binoculars']);
});

it("shows a user's own theme until the panel takes the choice away", function () {
    withUnencryptedCookie('appearance', 'light')->get('/workshop/login')->assertSee('data-appearance="light"', false);

    $fixed = new Appearance(request()->duplicate(cookies: ['appearance' => 'light']), look()->defaultThemeMode(ThemeMode::Dark)->withoutThemeSwitcher()->definition()->look);
    expect($fixed->isDark)->toBeTrue();
});

it('serves the manifest to a browser that sends no cookie', function () {
    $response = get('/workshop/manifest.webmanifest')->assertOk()->assertHeader('Content-Type', 'application/manifest+json');

    expect($response->json())->toBe([
        'name' => 'The "Workshop"', 'short_name' => 'The "Workshop"', 'start_url' => '/workshop', 'scope' => '/workshop', 'display' => 'standalone',
        'icons' => [['src' => '/touch.png', 'sizes' => '180x180']], 'theme_color' => '#fafaf9',
    ])->and($response->headers->getCookies())->toBe([]);
});

it('takes nothing that could leave its attribute, its declaration or its site', function (Closure $set) {
    expect($set)->toThrow(InvalidArgumentException::class);
})->with([
    'a script' => fn () => look()->brandLogo('javascript:alert(1)'),
    'a data URL' => fn () => look()->favicon('data:image/svg+xml,<svg/>'),
    "another site's without a scheme" => fn () => look()->touchIcon('//example.com/a.png'),
    'a backslash' => fn () => look()->darkModeBrandLogo('/\\example.com/a.png'),
    'a relative path' => fn () => look()->brandLogoCollapsed('logo.svg'),
    'a line break' => fn () => look()->brandLogo("/logo.svg\n"),
    'a height that ends its rule' => fn () => look()->brandLogoHeight('2rem;}body{display:none'),
    'a color that ends its rule' => fn () => Colors::make()->primary('red;}'),
    'a see-through color' => fn () => Colors::make()->primary('#1447e680'),
    "a color of the panel's own" => fn () => Colors::make()->register('danger', 'red'),
    'a name that ends its rule' => fn () => Colors::make()->register('teal{}', 'red'),
    'a bar that ends its rule' => fn () => ThemeColor::make('#fff')->dark('var(--x)'),
    'a font that ends its string' => fn () => Font::make('Lexend";}'),
    "a font's script" => fn () => Font::make('Lexend')->url('javascript:alert(1)'),
    "a theme of another site's" => fn () => look()->theme('https://example.com/theme.css'),
    'a theme outside the directory' => fn () => look()->theme('/build/../../.env.css'),
    'a theme that is no stylesheet' => fn () => look()->theme('/index.php'),
    "a theme of Halogen's name" => fn () => Theme::make('halogen-react', 3, __DIR__),
    'a theme of a path' => fn () => Theme::make('../soft', 3, __DIR__),
]);

it('names every environment but production', function () {
    $of = fn (string $name): mixed => (look()->environmentIndicator()->definition()->look->environment ?? fn () => null)($name)?->toSchema();

    expect($of('production'))->toBeNull()
        ->and($of('staging'))->toEqual(new Halogen\Schema\EnvironmentIndicator(Color::Warning, 'Staging'))
        ->and($of('local'))->toEqual(new Halogen\Schema\EnvironmentIndicator(Color::Info, 'Local'))
        ->and(EnvironmentIndicator::of('production')->toSchema()->color)->toBe(Color::Danger);
});

it("loads the application's own theme in place of the renderer's", function () {
    $public = storage_path('framework/testing/look');
    File::ensureDirectoryExists("{$public}/build");
    File::put("{$public}/build/theme.css", ':root{}');
    app()->usePublicPath($public);
    $look = look()->theme('/build/theme.css')->definition()->look;
    $before = $look->version();

    expect($look->fileProblems())->toBe([]);
    File::put("{$public}/build/theme.css", ':root{--radius:0}');
    expect($look->version())->not->toBe($before)
        ->and(look()->theme('/build/gone.css')->definition()->look->fileProblems())->toBe(["theme(): [/build/gone.css] isn't in the public directory. Build it first."]);
});

it('refuses a theme or an icon set that it could not draw', function () {
    $theme = fn (string $id, int $contract, string $directory = 'theme'): Theme => Theme::make($id, $contract, dirname(__DIR__)."/Fixtures/Plugins/{$directory}");
    $definition = fn (Panel $panel) => fn () => $panel->definition();

    expect($definition(look()->themePreset($theme('soft', 2))))->toThrow(InvalidDeclarations::class, 'follows version 2 of the theme contract, and this Halogen draws version 3. Update the theme.')
        ->and($definition(look()->themePreset($theme('soft', 3))->themePreset($theme('soft', 3, 'broken-theme'))))->toThrow(InvalidDeclarations::class, 'two themes have the ID [soft]')
        ->and($definition(look()->themePreset($theme('redirects', 3))->assetModules([AssetModule::embedded('redirects', dirname(__DIR__).'/Fixtures/Plugins/dist', 'redirects.js')])))->toThrow(InvalidDeclarations::class, 'two packages serve their files under [redirects]')
        ->and(look()->themePreset($theme('soft', 3))->definition()->look->fileProblems())->toBe([])
        ->and(look()->themePreset($theme('soft', 3, 'broken-theme'))->definition()->look->fileProblems())->toBe([
            "themePreset(): [soft]: theme.css loads [https://fonts.example.com/soft.css]. The panel's policy takes no other site's in style-src: ship the file with the theme.",
            "themePreset(): [soft]: theme.css loads [data:font/woff2;base64,AAAA]. The panel's policy takes no data: URL in font-src: ship the file with the theme.",
            "themePreset(): [soft]: theme.css loads [/images/a.png]. That is the application's public directory, which has no file of the theme: name it relative to theme.css.",
            'themePreset(): [soft]: theme.css loads [../theme/theme.css]. It lies outside the theme.',
            'themePreset(): [soft]: theme.css loads [missing.png]. The theme has no missing.png.',
        ])
        ->and(look()->iconSet(IconSet::make('shop', dirname(__DIR__).'/Fixtures/Plugins/icons.json')->icon(IconAlias::DashboardNavigationItem, new CustomIcon('shop-gone')))->definition()->look->fileProblems())->toBe([
            'iconSet(): [shop]: a drawing is no list of SVG shapes with the attributes that a drawing may have.',
            "iconSet(): [shop]: an icon that the set gives a place isn't among its drawings.",
        ]);
});

it('refuses a color that the panel does not have', function () {
    $check = fn (Colors $colors) => fn () => app(Declarations::class)->check([new TealResource], look()->colors($colors)->definition());

    expect($check(Colors::make()))->toThrow(InvalidDeclarations::class, "TealResource::form() names the color [teal], which the panel doesn't have.")
        ->and($check(Colors::make()->register('teal', '#0d9488')))->not->toThrow(InvalidDeclarations::class);
});

it('measures the colors of a look, in the modes that the panel shows', function () {
    $file = public_path('build/faded.css');
    File::ensureDirectoryExists(dirname($file));
    File::put($file, ':root { --background: #fafaf9; --muted-foreground: #a3a6ad; }');
    $pairs = ThemeCheck::ofPanel(look()->stylesheet('/build/faded.css')->defaultThemeMode(ThemeMode::Light)->withoutThemeSwitcher()->definition());
    File::delete($file);

    expect(array_filter($pairs, fn (string $pair): bool => str_starts_with($pair, '--muted-foreground on --background is ')))->toHaveCount(1)
        ->and(implode($pairs))->not->toContain('in dark mode')
        // Halogen's own look keeps the rules, so the renderer's stylesheet alone isn't measured.
        ->and(ThemeCheck::ofPanel(look()->definition()))->toBe([]);
});
