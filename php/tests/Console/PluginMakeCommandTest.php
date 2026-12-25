<?php

declare(strict_types=1);

use Halogen\Console\HalogenRequirement;
use Halogen\Panel;
use Halogen\Panels;
use Halogen\Plugin;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Process;
use Illuminate\Support\Str;

uses(ScratchTestCase::class);

/** @return array<int, string> The files under a directory of the application. */
function filesUnder(string $directory): array
{
    $files = array_map(fn (SplFileInfo $file): string => str_replace(base_path($directory).'/', '', $file->getPathname()), File::allFiles(base_path($directory), hidden: true));

    return collect($files)->sort()->values()->all();
}

function panelOfThePlugins(Plugin ...$plugins): void
{
    app()->forgetInstance(Panels::class);
    app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->plugins(array_values($plugins))->definition());
}

beforeEach(fn () => panelOfThePlugins());

// A class of its own for each case, since PHP keeps one that it has read.
it('writes a plugin that the panel boots with, and its test', function (string $name, bool $isElement, array $module, string $says) {
    ScratchTestCase::command('make:halogen-plugin', ['name' => $name, '--element' => $isElement])->expectsOutputToContain("->plugins([{$name}::make()])")->assertSuccessful();

    $kebab = Str::kebab($name);
    $class = ScratchTestCase::written("App\Admin\Plugins\\{$name}", Plugin::class);
    panelOfThePlugins(new $class);
    ScratchTestCase::assertPluginConforms($kebab, resource_path('js/halogen'));
    expect(filesUnder("resources/halogen/{$kebab}"))->toBe($module)
        ->and(File::get(app_path("Admin/Plugins/{$name}.php")))->toContain("AssetModule::embedded('{$kebab}', resource_path('halogen/{$kebab}'), '{$kebab}.js')", $says)
        ->and(File::get(base_path("tests/Feature/{$name}PluginTest.php")))->toContain("assertPluginConforms('{$kebab}', resource_path('js/halogen'), 'admin')");
})->with([
    'custom elements' => ['StockAlerts', true, ['stock-alerts-notice.js', 'stock-alerts.js'], "->renderHooks([HookComponent::make(RenderHook::SidebarNavEnd, 'StockAlertsNotice')])"],
    "the panel's renderer" => ['PriceAlerts', false, ['price-alerts.js'], "->renderer('plain')"],
]);

it('writes the repository of a plugin', function () {
    Date::setTestNow('2026-12-23 10:00:00');
    ScratchTestCase::command('make:halogen-plugin', ['name' => 'Redirects', '--package' => true, '--vendor' => 'Acme', '--repository' => 'https://github.com/acme/acme-halogen-redirects.git', '--migration' => true, '--element' => true])
        ->expectsOutputToContain('composer require acme/halogen-redirects:@dev')->assertSuccessful();

    $root = base_path('packages/acme-halogen-redirects');
    $composer = File::json("{$root}/composer.json");
    expect(filesUnder('packages/acme-halogen-redirects'))->toBe([
        '.gitattributes', '.github/dependabot.yml', '.github/workflows/compatibility.yml', '.github/workflows/php.yml', '.github/workflows/release.yml', '.github/workflows/ui.yml', '.github/workflows/zizmor.yml', '.gitignore',
        'CHANGELOG.md', 'CONTRIBUTING.md', 'LICENSE', 'README.md', 'SECURITY.md', 'composer.json',
        'php/README.md', 'php/config/acme-halogen-redirects.php', 'php/database/migrations/2026_12_23_100000_create_redirects_table.php', 'php/dist/redirects-notice.js', 'php/dist/redirects.js',
        'php/phpstan.neon.dist', 'php/phpunit.xml.dist', 'php/resources/js/halogen/redirects-notice.schema.json', 'php/src/Redirects.php', 'php/src/RedirectsServiceProvider.php',
        'php/tests/AdminPanelProvider.php', 'php/tests/RedirectsTest.php', 'php/tests/TestCase.php',
        'stylelint.config.mjs', 'ui/.gitignore', 'ui/package.json', 'ui/resources/js/halogen/redirects-notice.schema.json', 'ui/src/redirects-notice.js', 'ui/src/redirects.js', 'ui/tests/elements.test.ts',
    ])
        ->and($composer)->toMatchArray([
            'name' => 'acme/halogen-redirects',
            'support' => ['source' => 'https://github.com/acme/acme-halogen-redirects'],
            'autoload' => ['psr-4' => ['Acme\Redirects\\' => 'php/src/']],
            'extra' => ['laravel' => ['providers' => ['Acme\Redirects\RedirectsServiceProvider']]],
        ])
        ->and($composer)->toHaveKey('config.vendor-dir', 'php/vendor')
        // The browser gets the same files from each language's package.
        ->and(File::hash("{$root}/php/dist/redirects-notice.js"))->toBe(File::hash("{$root}/ui/src/redirects-notice.js"))
        ->and(File::get("{$root}/php/src/RedirectsServiceProvider.php"))->toContain('loadMigrationsFrom')
        ->and(File::get("{$root}/README.md"))->toContain('| PHP | `composer require acme/halogen-redirects` | [Guide](php/README.md) |', '(https://github.com/acme/acme-halogen-redirects/issues)')
        ->and(File::get("{$root}/php/README.md"))->toContain("```\n\nThen run `php artisan migrate`, which creates the plugin's table.\n\nLaravel")
        ->and(File::get("{$root}/CONTRIBUTING.md"))->toContain('DB_CONNECTION=mariadb DB_DATABASE=redirects vendor/bin/phpunit', "npm test\nnpm run build", 'into `php/`')
        ->and(File::get("{$root}/SECURITY.md"))->toContain('(https://github.com/acme/acme-halogen-redirects/security/advisories/new)', '`composer audit`')
        ->and(File::get("{$root}/SECURITY.md"))->not->toContain('halogen:doctor')
        ->and(File::get("{$root}/.github/workflows/compatibility.yml"))->toContain('checks the plugin as')->toEndWith("      language: php\n      package: acme/halogen-redirects\n      plugin: Acme\Redirects\Redirects::make\n")
        ->and(File::json("{$root}/ui/package.json")['scripts'] ?? [])->toHaveKey('copy:php', 'rm -rf ../php/dist ../php/resources/js && cp -R src ../php/dist && cp -R resources/js ../php/resources/js');
    foreach (File::allFiles($root, hidden: true) as $file) {
        // GitHub's own expressions have a dollar sign.
        expect(preg_match('/(?<!\$)\{\{ /', $file->getContents()))->toBe(0, $file->getPathname());
    }
});

it('pins the commit of a checkout, in the package and in its workflow', function () {
    Process::fake(['*' => "php/\n".str_repeat('a', 40)."\n"]);
    ScratchTestCase::command('make:halogen-plugin', ['name' => 'Tags', '--package' => true, '--repository' => 'https://github.com/halogenhq/halogen-tags'])
        ->expectsOutputToContain('npm install --save-dev @acme/plain')->assertSuccessful();

    $root = base_path('packages/halogen-tags');
    expect(File::json("{$root}/composer.json"))->toMatchArray(['name' => 'halogen/tags', 'repositories' => [['type' => 'path', 'url' => '.halogen/php', 'options' => ['reference' => 'none', 'versions' => ['halogen/halogen' => 'dev-main']]]]])
        ->and(substr_count(File::get("{$root}/.github/workflows/php.yml"), 'ref: '.str_repeat('a', 40)))->toBe(2)
        ->and(File::get("{$root}/CONTRIBUTING.md"))->toContain('git -C .halogen checkout '.str_repeat('a', 40), 'for the `plain` renderer')
        ->and(File::get("{$root}/CONTRIBUTING.md"))->not->toContain('DB_CONNECTION')
        ->and(File::get("{$root}/ui/vite.config.ts"))->not->toContain('{{')
        ->and(File::get("{$root}/.github/workflows/compatibility.yml"))->toEndWith("      plugin: Halogen\Tags\Tags::make\n      renderers: plain\n")
        ->and(File::exists("{$root}/php/resources/js/halogen/.gitkeep"))->toBeTrue()
        ->and(File::exists("{$root}/php/database"))->toBeFalse();
});

it('requires the release that the application runs, or its commit', function (string $version, ?string $reference, string $git, string $constraint, ?string $commit) {
    Process::fake(['*' => $git === '' ? Process::result(exitCode: 128) : $git]);
    $requirement = HalogenRequirement::of($version, $reference, __DIR__);

    expect($requirement->constraint)->toBe($constraint)->and($requirement->commit)->toBe($commit);
})->with([
    'a release' => ['v0.7.2', null, "php/\nabc", '^0.7', null],
    'one before a release' => ['0.8.0-beta.1', null, '', '^0.8.0-beta.1', null],
    "Packagist's main" => ['dev-main', str_repeat('b', 40), '', 'dev-main#'.str_repeat('b', 40), null],
    'a checkout of the monorepo' => ['dev-main', null, "php/\nabc", 'dev-main', 'abc'],
    "another repository's directory" => ['dev-main', null, "vendor/halogen/\nabc", 'dev-main', null],
    'no version' => ['1.0.0+no-version-set', null, '', 'dev-main', null],
]);

it('leaves what exists alone, and says what a plugin lacks', function (array $parameters, string $says) {
    /** @var array<string, mixed> $parameters */
    File::ensureDirectoryExists(base_path('packages/halogen-tags'));
    File::put(base_path('packages/halogen-tags/README.md'), 'mine');
    ScratchTestCase::command('make:halogen-plugin', $parameters)->expectsOutputToContain($says)->assertFailed();

    expect(filesUnder('packages'))->toBe(['halogen-tags/README.md'])->and(File::exists(app_path('Admin')))->toBeFalse();
})->with([
    [['name' => 'Tags', '--package' => true, '--repository' => 'https://github.com/halogenhq/halogen-tags'], 'already exists'],
    [['name' => 'Tags', '--package' => true], '--repository, such as https://github.com/acme/halogen-tags'],
    [['name' => 'Tags', '--package' => true, '--repository' => 'https://github.com/a/b"; evil'], '--repository, such as'],
    [['name' => 'Tags', '--vendor' => 'acme'], 'pass --package too'],
    [['name' => 'Tags', '--panel' => 'desk'], 'No panel has the ID [desk]'],
    [['name' => 'Panel'], 'is no name for a plugin'],
    [['name' => '2fa'], 'is no name for a plugin'],
    [['name' => 'list'], 'is no name for a plugin'],
    [['name' => 'PANEL'], 'is no name for a plugin'],
    [['name' => 'RenderHook', '--element' => true], 'is no name for a plugin'],
    [['name' => 'Tags', '--package' => true, '--vendor' => 'a/../../../x', '--repository' => 'https://github.com/a/b'], '[a/../../../x] is no name for a vendor'],
    [['name' => 'Tags', '--package' => true, '--vendor' => 'Acme "x', '--repository' => 'https://github.com/a/b'], 'is no name for a vendor'],
    [['name' => 'Tags', '--package' => true, '--vendor' => '37signals', '--repository' => 'https://github.com/a/b'], '[37signals] is no name for a vendor'],
    [['name' => 'Tags', '--package' => true, '--vendor' => 'acme.io', '--repository' => 'https://github.com/a/b'], 'is no name for a vendor'],
    [['name' => 'Tags', '--package' => true, '--vendor' => 'namespace', '--repository' => 'https://github.com/a/b'], 'is no name for a vendor'],
]);

it("refuses a package's plugin that its tests import another class as", function (string $name) {
    ScratchTestCase::command('make:halogen-plugin', ['name' => $name, '--package' => true, '--repository' => 'https://github.com/acme/tags'])->expectsOutputToContain('is no name for a plugin')->assertFailed();

    expect(File::exists(base_path('packages')))->toBeFalse();
})->with(['User', 'Gate', 'PanelProvider', 'AdminPanelProvider', 'PlainRenderer', 'Inertia', 'Halogen']);

it('gives each file of a package names that PHP takes', function () {
    ScratchTestCase::command('make:halogen-plugin', ['name' => 'Users', '--package' => true, '--element' => true, '--migration' => true, '--repository' => 'https://github.com/acme/users'])->assertSuccessful();

    foreach (File::allFiles(base_path('packages/halogen-users/php')) as $file) {
        if ($file->getExtension() === 'php') {
            expect(Process::run([PHP_BINARY, '-l', $file->getPathname()])->successful())->toBeTrue($file->getPathname());
        }
    }
});
