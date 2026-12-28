<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\HookComponent;
use Halogen\Panel;
use Halogen\RendererBundle;
use Halogen\Schema\RenderHook;
use Halogen\Testing\ContractValidator;
use Illuminate\Console\Command;
use Illuminate\Contracts\Console\PromptsForMissingInput;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\Str;
use PhpToken;

final class PluginMakeCommand extends Command implements PromptsForMissingInput
{
    use WritesPackages;

    protected $signature = 'make:halogen-plugin
    {name : The plugin, such as Redirects}
    {--element : Write its module as custom elements, which every renderer draws}
    {--package : Make it a repository under packages/ for other applications to install, with its package in php/, its frontend in ui/ and its workflows}
    {--vendor= : With --package, who publishes it, such as acme. Halogen\'s own has none}
    {--repository= : With --package, the URL of its repository}
    {--migration : With --package, a migration of its own table, and tests on each database engine}
    {--panel=admin : The ID of the panel whose directory and renderer the plugin is for}';

    protected $description = 'Create a plugin of the panel, or one to publish';

    // What the plugin's file imports, and the names that PHP keeps with no token of their own. PHP reads each in any case.
    private const array TAKEN = ['assetmodule', 'hookcomponent', 'panel', 'plugin', 'renderhook', 'bool', 'false', 'float', 'int', 'iterable', 'mixed', 'never', 'null', 'object', 'parent', 'self', 'string', 'true', 'void'];

    // What the tests of a package import beside it, and the providers beside `<Plugin>ServiceProvider`.
    private const array TAKEN_BY_TESTS = ['adminpanelprovider', 'gate', 'panelprovider', 'user', 'halogen', 'inertia'];

    public function __construct(private readonly Filesystem $files)
    {
        parent::__construct();
    }

    public function handle(): int
    {
        $class = Str::studly($this->textArgument('name'));
        if (preg_match('/^[A-Z][A-Za-z0-9]*$/D', $class) !== 1 || ! PhpToken::tokenize("<?php {$class}")[1]->is(T_STRING) || in_array(strtolower($class), self::TAKEN, true)) {
            return $this->refuseName();
        }
        if (! $this->option('package') && ($this->option('vendor') || $this->option('repository') || $this->option('migration'))) {
            $this->components->error('--vendor, --repository and --migration are a package\'s: pass --package too.');

            return self::FAILURE;
        }
        $panel = $this->packagePanel();
        if ($panel === null) {
            return self::FAILURE;
        }
        if ($this->option('package') && in_array(strtolower($class), [...self::TAKEN_BY_TESTS, strtolower(class_basename($panel->rendererClass))], true)) {
            return $this->refuseName();
        }

        return ($this->option('package') ? $this->makePackage($class, $panel) : $this->makeInApplication($class, $panel)) ? self::SUCCESS : self::FAILURE;
    }

    private function refuseName(): int
    {
        $this->components->error("[{$this->textArgument('name')}] is no name for a plugin's class: give one such as Redirects.");

        return self::FAILURE;
    }

    private function makeInApplication(string $name, DrawnPanel $panel): bool
    {
        $namespace = $this->inPanel(rtrim($this->laravel->getNamespace(), '\\'), 'Plugins');
        $kebab = Str::kebab($name);
        $file = Str::after($this->laravel->path(Str::studly($panel->id)."/Plugins/{$name}.php"), $this->laravel->basePath().DIRECTORY_SEPARATOR);
        $test = "tests/Feature/{$name}PluginTest.php";
        $module = $this->module($name, $kebab, $kebab, "resources/halogen/{$kebab}", 'resources/js/halogen', $panel->renderer);
        if ($this->refusesExisting([$file, $test, ...array_keys($module)])) {
            return false;
        }
        $this->put($file, $this->sortImports($this->fill('plugin', [
            'namespace' => $namespace,
            'class' => $name,
            'title' => Str::headline($name),
            'directory' => "resource_path('halogen/{$kebab}')",
            ...$this->moduleValues($name, $kebab, $kebab, $panel->renderer),
        ])));
        $this->put($test, $this->sortImports($this->fill('plugin-test', ['class' => "{$name}PluginTest", 'id' => $kebab, 'panel' => $panel->id])));
        array_map($this->put(...), array_keys($module), $module);
        $this->components->bulletList([
            "Add it to the panel with [->plugins([{$name}::make()])].",
            $this->option('element')
                ? "Draw the plugin's own components in [resources/halogen/{$kebab}], and name each in the module's components()."
                : "Build the plugin's components for the [{$panel->renderer->id}] renderer into [resources/halogen/{$kebab}/{$kebab}.js], and name each in the module's components().",
            ...($this->option('element') && ! ContractValidator::isInstalled() ? ['Run [composer require --dev opis/json-schema], with which the plugin\'s test checks the props of its components.'] : []),
        ]);

        return true;
    }

    private function makePackage(string $class, DrawnPanel $panel): bool
    {
        $name = $this->packageName($class);
        $repository = $name === null ? null : $this->repositoryUrl($name);
        if ($name === null || $repository === null) {
            return false;
        }
        $isElement = (bool) $this->option('element');
        $table = Str::snake($class);
        $files = [
            ...$this->packageFiles(),
            ...$this->uiFiles(),
            '.github/workflows/ui.yml' => 'plugin/ui.yml',
            "php/src/{$class}.php" => 'plugin',
            "php/src/{$class}ServiceProvider.php" => 'package/service-provider',
            "php/config/{$name->id}.php" => 'package/config',
            "php/tests/{$class}Test.php" => 'package/plugin-test',
            ...$isElement
                ? ['ui/package.json' => 'plugin/package.element.json', 'ui/tests/elements.test.ts' => 'plugin/elements.test.ts']
                : ['ui/package.json' => 'plugin/package.renderer.json', "ui/src/{$name->kebab}.ts" => 'plugin/entry.ts'],
            ...$this->option('migration') ? ['php/database/migrations/'.now()->format('Y_m_d_His')."_create_{$table}_table.php" => 'package/migration'] : [],
        ];
        // What `npm run build` copies from ui/.
        $modules = [
            ...$isElement ? $this->module($class, $name->kebab, $name->id, 'ui/src', 'ui/resources/js/halogen', $panel->renderer) : ['ui/resources/js/halogen/.gitkeep' => '', 'php/resources/js/halogen/.gitkeep' => ''],
            ...$this->module($class, $name->kebab, $name->id, 'php/dist', 'php/resources/js/halogen', $panel->renderer),
        ];
        $at = fn (string $path): string => "packages/{$name->repository}/{$path}";
        if ($this->refusesExisting(array_map($at, array_keys([...$files, ...$modules])))) {
            return false;
        }
        $provider = addslashes($name->namespace);
        $values = [
            ...$this->packageValues($name, 'plugin', Str::headline($class), "plugins([{$class}::make()])", $panel, $repository),
            ...$this->moduleValues($class, $name->kebab, $name->id, $panel->renderer),
            ...$this->testCaseValues(["{$name->namespace}\\{$class}ServiceProvider"]),
            'plugin' => $class,
            'directory' => "__DIR__.'/../dist'",
            'env' => Str::upper($table),
            'table' => $table,
            'bundle' => $isElement ? 'src' : 'dist',
            'renderers' => $isElement ? '' : "\n      renderers: {$panel->renderer->id}",
            'extra' => "\n".<<<JSON
                    "extra": {
                        "laravel": {
                            "providers": [
                                "{$provider}\\\\{$class}ServiceProvider"
                            ]
                        }
                    },
                JSON,
            'readme_database' => '',
        ];
        $migrations = $this->option('migration') ? [
            'php/phpstan.neon.dist' => "\n    databaseMigrationsPath:\n        - database/migrations",
            "php/src/{$class}ServiceProvider.php" => "\n        \$this->loadMigrationsFrom(__DIR__.'/../database/migrations');",
        ] : [];
        if ($this->option('migration')) {
            $values['readme_database'] = "Then run `php artisan migrate`, which creates the plugin's table.\n\n";
        }
        $values = $this->withParts($values, [
            'readme_part' => ['package/readme.plugin.md'],
            'contributing_tests' => ['package/contributing.md', ...$this->option('migration') ? ['package/contributing.databases.md'] : []],
            'frontend' => [$isElement ? 'plugin/contributing.element.md' : 'plugin/contributing.renderer.md'],
            'contributing_release' => ['package/contributing.release.md'],
            'contributing_first_release' => ['package/contributing.first-release.md'],
            'copies' => ['plugin/package.copy.json'],
            'test_job' => [$this->option('migration') ? 'package/ci.test.engines.yml' : 'package/ci.test.yml'],
            'dependabot_languages' => ['package/dependabot.yml', 'plugin/dependabot.ui.yml'],
            'release_checks' => ['package/release.check.yml'],
            'release_jobs' => ['package/release.yml'],
        ]);
        foreach ($modules as $path => $text) {
            $this->put($at($path), $text);
        }
        if (! $isElement) {
            $config = $this->viteConfig($panel->renderer, "src/{$name->kebab}.ts", 'dist', "{$name->kebab}.js", 'build', 'watch');
            $this->put($at('ui/vite.config.ts'), $config);
            $values['packages'] = implode(' ', array_unique([$panel->renderer->package, ...ModuleSource::packages($config)]));
        }
        $this->writePackage($name, $files, $values, $migrations);
        $this->components->bulletList([$isElement
            ? "Install what the elements' tests need with [npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom] in [{$at('ui')}], and copy the elements into the package with [npm run build]."
            : "Install what the build needs with [npm install --save-dev {$values['packages']}] in [{$at('ui')}], and build the module into the package with [npm run build].",
        ]);

        return true;
    }

    /** @return array<string, string> */
    private function moduleValues(string $class, string $kebab, string $id, RendererBundle $renderer): array
    {
        $isElement = (bool) $this->option('element');

        return [
            'hook_imports' => $isElement ? "\nuse ".HookComponent::class.";\nuse ".RenderHook::class.';' : '',
            'hooks' => $isElement ? "\n            ->renderHooks([HookComponent::make(RenderHook::SidebarNavEnd, '{$class}Notice')])" : '',
            'id' => $id,
            'kebab' => $kebab,
            'schema' => (string) Panel::SCHEMA,
            'module' => $isElement ? "components(['{$class}Notice'])" : "renderer('{$renderer->id}')",
        ];
    }

    /** @return array<string, string> The module's files, by their paths. */
    private function module(string $class, string $kebab, string $id, string $directory, string $schemas, RendererBundle $renderer): array
    {
        $title = Str::headline($class);
        $values = ['plugin' => $class, 'title' => $title, 'kebab' => $kebab, 'id' => $id, 'renderer_id' => $renderer->id];
        if (! $this->option('element')) {
            return ["{$directory}/{$kebab}.js" => $this->fill('plugin/module.renderer.js', $values)];
        }
        $notice = ['name' => "{$class}Notice", 'props' => "{$class}NoticeProps", 'title' => $title, 'tag' => "{$kebab}-notice", 'kebab' => "{$kebab}-notice"];
        $types = Str::startsWith($directory, 'resources/') ? '../../js/halogen' : '../resources/js/halogen';

        return [
            "{$directory}/{$kebab}.js" => $this->fill('plugin/module.element.js', $values),
            "{$directory}/{$kebab}-notice.js" => $this->fill('element.hook.js', [...$notice, 'types' => "{$types}/{$kebab}-notice.schema"]),
            "{$schemas}/{$kebab}-notice.schema.json" => $this->fill('component.schema.json', $notice),
        ];
    }

    /** @return array<string, string> */
    protected function promptForMissingArgumentsUsing(): array
    {
        return ['name' => 'What should the plugin be named?'];
    }
}
