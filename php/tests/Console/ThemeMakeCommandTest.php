<?php

declare(strict_types=1);

use Halogen\Icons\IconSet;
use Halogen\Panel;
use Halogen\Panels;
use Halogen\React\React;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Theme;
use Illuminate\Support\Facades\File;

uses(ScratchTestCase::class);

beforeEach(fn () => app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->definition()));

it("writes the panel's own theme from the renderer's stub", function () {
    ScratchTestCase::command('make:halogen-theme')
        ->expectsOutputToContain('npm install --save-dev tailwindcss @tailwindcss/cli @acme/plain')
        ->expectsOutputToContain("->theme('/build/halogen/theme.css')")->assertSuccessful();
    ScratchTestCase::command('make:halogen-theme')->expectsOutputToContain('already exists')->assertFailed();

    expect(File::get(resource_path('css/halogen/theme.css')))->toBe("@import '@acme/plain/app.css';\n/* npm run build:halogen-theme */\n")
        ->and(File::json(base_path('package.json'))['scripts'])->toHaveKeys(['build', 'build:halogen-theme', 'watch:halogen-theme']);
});

it('writes the repository of a theme that conforms', function () {
    ScratchTestCase::command('make:halogen-theme', ['name' => 'Soft', '--package' => true, '--vendor' => 'acme', '--repository' => 'https://github.com/acme/acme-halogen-soft-theme'])
        ->expectsOutputToContain('->themePreset(SoftTheme::make())')->assertSuccessful();

    $root = base_path('packages/acme-halogen-soft-theme');
    require "{$root}/php/src/SoftTheme.php";
    $theme = (new ReflectionMethod('Acme\SoftTheme\SoftTheme::make'))->invoke(null);
    assert($theme instanceof Theme);
    ScratchTestCase::assertThemeConforms($theme, React::class);
    expect($theme->id)->toBe('acme-halogen-soft-theme')
        ->and(File::hash("{$root}/php/dist/theme.css"))->toBe(File::hash("{$root}/ui/src/theme.css"))
        ->and(File::json("{$root}/ui/package.json")['repository'] ?? null)->toBe('https://github.com/acme/acme-halogen-soft-theme')
        ->and(File::get("{$root}/.github/workflows/release.yml"))->toContain('  php:', '  npm:', 'package-manager-cache: false', 'p2/acme/halogen-soft-theme.json')
        ->and(File::get("{$root}/.github/workflows/compatibility.yml"))->toEndWith("      plugin: Acme\SoftTheme\SoftTheme::make\n      mode: theme\n")
        ->and(File::get("{$root}/CONTRIBUTING.md"))->toContain('into `php/dist/`', '**npm:** set the version in `ui/package.json`')
        ->and(File::json("{$root}/composer.json"))->not->toHaveKey('extra');
});

it('writes the repository of an icon set that conforms', function () {
    ScratchTestCase::command('make:halogen-icon-set', ['name' => 'Phosphor', '--repository' => 'https://github.com/halogenhq/halogen-phosphor-icons'])
        ->expectsOutputToContain('php/icons.json')->assertSuccessful();

    require base_path('packages/halogen-phosphor-icons/php/src/PhosphorIcons.php');
    $icons = (new ReflectionMethod('Halogen\PhosphorIcons\PhosphorIcons::make'))->invoke(null);
    assert($icons instanceof IconSet);
    ScratchTestCase::assertIconSetConforms($icons);
    expect($icons->id)->toBe('phosphor-icons')
        ->and(File::get(base_path('packages/halogen-phosphor-icons/.github/workflows/compatibility.yml')))->toEndWith("      plugin: Halogen\PhosphorIcons\PhosphorIcons::make\n      mode: icon-set\n")
        ->and(File::get(base_path('packages/halogen-phosphor-icons/CONTRIBUTING.md')))->toContain('`php/icons.json`', 'starts with `phosphor-icons-`')
        ->and(File::get(base_path('packages/halogen-phosphor-icons/CONTRIBUTING.md')))->not->toContain('npm')
        ->and(File::exists(base_path('packages/halogen-phosphor-icons/ui')))->toBeFalse();
});

it('says what a theme or an icon set lacks', function (string $command, array $parameters, string $says) {
    /** @var array<string, mixed> $parameters */
    ScratchTestCase::command($command, $parameters)->expectsOutputToContain($says)->assertFailed();

    expect(File::exists(base_path('packages')))->toBeFalse()->and(File::exists(resource_path('css/halogen')))->toBeFalse();
})->with([
    ['make:halogen-theme', ['name' => 'Soft'], 'takes a name and --package'],
    ['make:halogen-theme', ['--package' => true], 'takes a name and --package'],
    ['make:halogen-theme', ['--vendor' => 'acme'], 'pass --package too'],
    ['make:halogen-theme', ['--panel' => 'desk'], 'No panel has the ID [desk]'],
    ['make:halogen-theme', ['name' => 'Theme', '--package' => true], 'is no name for a theme'],
    ['make:halogen-theme', ['name' => 'Soft', '--package' => true], '--repository, such as https://github.com/acme/halogen-soft-theme'],
    ['make:halogen-theme', ['name' => 'Soft', '--package' => true, '--vendor' => 'a/../../x', '--repository' => 'https://github.com/a/b'], '[a/../../x] is no name for a vendor'],
    ['make:halogen-icon-set', ['name' => 'Phosphor', '--vendor' => '37signals', '--repository' => 'https://github.com/a/b'], '[37signals] is no name for a vendor'],
    ['make:halogen-icon-set', ['name' => 'Icons'], 'is no name for an icon set'],
    ['make:halogen-icon-set', ['name' => 'Phosphor'], '--repository, such as https://github.com/acme/halogen-phosphor-icons'],
]);
