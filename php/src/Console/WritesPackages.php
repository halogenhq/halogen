<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\HalogenServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Illuminate\Support\Str;
use Inertia\ServiceProvider as InertiaServiceProvider;

/**
 * Writes the repository of a plugin, a theme or an icon set under `packages/`, with its PHP package in `php/`.
 *
 * @internal
 */
trait WritesPackages
{
    use NamesPanel, ReadsText, ResolvesStubs, WritesFiles;

    /** Null where the vendor is no name for the namespace that PHP keeps the package in, and for the paths and the JSON that it is written to. */
    private function packageName(string $class): ?PackageName
    {
        $vendor = $this->textOption('vendor');
        $namespace = $vendor === null ? 'Halogen' : Str::studly($vendor);
        // `Namespace\Redirects` is a name relative to the current namespace.
        if (preg_match('/^[A-Z][A-Za-z0-9]*$/D', $namespace) !== 1 || strtolower($namespace) === 'namespace') {
            $this->components->error("[{$vendor}] is no name for a vendor, which the package's namespace starts with: give one such as acme.");

            return null;
        }

        return new PackageName($class, $vendor);
    }

    private function repositoryUrl(PackageName $name): ?string
    {
        $url = rtrim((string) $this->textOption('repository'), '/');
        if (preg_match('~^https://[a-z0-9.-]+/[\w.-]+/[\w.-]+$~iD', $url) !== 1) {
            $this->components->error("Give the URL of the package's repository with --repository, such as https://github.com/acme/{$name->repository}.");

            return null;
        }

        return Str::chopEnd($url, '.git');
    }

    private function packagePanel(): ?DrawnPanel
    {
        $panel = $this->panel();
        if ($panel?->renderer === null || $panel->rendererClass === null) {
            $this->components->error("No panel has the ID [{$this->panelId()}] and pages: name one with --panel, whose renderer the tests draw with.");

            return null;
        }

        return new DrawnPanel($panel->id, $panel->renderer, $panel->rendererClass);
    }

    /**
     * @param  'icon set'|'plugin'|'theme'  $kind
     * @param  string  $adds  How a panel adds the package, such as `plugins([Redirects::make()])`.
     * @return array<string, string>
     */
    private function packageValues(PackageName $name, string $kind, string $title, string $adds, DrawnPanel $panel, string $repository): array
    {
        $halogen = HalogenRequirement::installed();

        return [
            'name' => $name->repository,
            'package' => $name->package,
            'namespace' => $name->namespace,
            'json_namespace' => addslashes($name->namespace),
            'class' => $name->class,
            'id' => $name->id,
            'kebab' => $name->kebab,
            'kind' => $kind,
            'keyword' => $kind === 'icon set' ? 'icons' : $kind,
            'title' => $title,
            'adds' => $adds,
            'repository' => $repository,
            'language' => 'php',
            'renderer_id' => $panel->renderer->id,
            'rendererClass' => $panel->rendererClass,
            'renderer' => class_basename($panel->rendererClass),
            'halogen' => $halogen->constraint,
            'checkout' => $halogen->commit === null ? '' : "\n".trim(strtr($this->stub('package/checkout.yml'), ['{{ commit }}' => $halogen->commit]), "\n"),
            'repositories' => $halogen->commit === null ? '' : <<<'JSON'

                    "repositories": [
                        {
                            "type": "path",
                            "url": ".halogen/php",
                            "options": { "reference": "none", "versions": { "halogen/halogen": "dev-main" } }
                        }
                    ],
                JSON,
            'contributing_checkout' => $halogen->commit === null ? '' : "This package builds on a commit of Halogen. Get it once, at the root of the repository:\n\n```shell\ngit clone https://github.com/halogenhq/halogen .halogen\ngit -C .halogen checkout {$halogen->commit}\n```\n\n",
            'repository_url' => $repository,
            // `composer audit` warns applications, which Packagist's bullet says.
            'advisory_check' => '',
            'extra' => '',
            'renderers' => '',
            'mode' => $kind === 'plugin' ? '' : "\n      mode: ".Str::kebab($kind),
        ];
    }

    /**
     * The files that each kind of package has, by their stubs.
     *
     * @return array<string, string>
     */
    private function packageFiles(): array
    {
        return [
            'composer.json' => 'package/composer.json',
            '.gitattributes' => 'package/gitattributes',
            '.gitignore' => 'package/gitignore',
            'README.md' => 'plugin/readme.md',
            'CHANGELOG.md' => 'plugin/changelog.md',
            'CONTRIBUTING.md' => 'plugin/contributing.md',
            'SECURITY.md' => 'plugin/security.md',
            'LICENSE' => 'plugin/license',
            '.github/dependabot.yml' => 'plugin/dependabot.yml',
            '.github/workflows/compatibility.yml' => 'plugin/compatibility.yml',
            '.github/workflows/php.yml' => 'package/ci.yml',
            '.github/workflows/release.yml' => 'plugin/release.yml',
            '.github/workflows/zizmor.yml' => 'plugin/zizmor.yml',
            'php/README.md' => 'package/readme.md',
            'php/phpstan.neon.dist' => 'package/phpstan.neon.dist',
            'php/phpunit.xml.dist' => 'package/phpunit.xml.dist',
            'php/tests/AdminPanelProvider.php' => 'package/panel-provider',
            'php/tests/TestCase.php' => 'package/test-case',
        ];
    }

    /**
     * The files of a frontend in `ui/`, by their stubs.
     *
     * @return array<string, string>
     */
    private function uiFiles(): array
    {
        return ['stylelint.config.mjs' => 'plugin/stylelint.config.mjs', 'ui/.gitignore' => 'plugin/gitignore'];
    }

    /**
     * Fills what the stubs of every language take from this one's.
     *
     * @param  array<string, string>  $values
     * @param  array<string, list<string>>  $parts  The stubs of each place.
     * @return array<string, string>
     */
    private function withParts(array $values, array $parts): array
    {
        $filled = [];
        foreach (['readme_languages' => ['package/readme.language.md'], 'advisory_languages' => ['package/security.md'], 'compatibility_languages' => ['package/compatibility.yml'], ...$parts] as $place => $stubs) {
            $texts = array_map(fn (string $stub): string => rtrim($this->fill($stub, $values), "\n"), $stubs);
            $filled[$place] = implode($place === 'release_jobs' ? "\n\n" : "\n", $texts);
        }

        return [...$values, ...$filled];
    }

    /**
     * @param  list<string>  $own  The package's service providers.
     * @return array<string, string>
     */
    private function testCaseValues(array $own): array
    {
        $aliases = [InertiaServiceProvider::class => 'InertiaServiceProvider'];
        $imports = [InertiaServiceProvider::class.' as InertiaServiceProvider', HalogenServiceProvider::class, ...$own, InteractsWithPanels::class, RefreshDatabase::class, ServiceProvider::class, 'Orchestra\Testbench\TestCase as Testbench'];
        $providers = [...array_map(fn (string $class): string => $aliases[$class] ?? class_basename($class), [InertiaServiceProvider::class, HalogenServiceProvider::class, ...$own]), 'AdminPanelProvider'];

        return [
            'imports' => implode("\n", array_map(fn (string $import): string => "use {$import};", $imports)),
            'providers' => implode("\n", array_map(fn (string $provider): string => "            {$provider}::class,", $providers)),
        ];
    }

    /**
     * @param  array<string, string>  $files  The stub of each path.
     * @param  array<string, string>  $values
     * @param  array<string, string>  $migrations  What the path's file says of them.
     */
    private function writePackage(PackageName $name, array $files, array $values, array $migrations = []): void
    {
        foreach ($files as $path => $stub) {
            $text = $this->fill($stub, ['migrations' => $migrations[$path] ?? '', ...$values]);
            $this->put("packages/{$name->repository}/{$path}", str_ends_with($path, '.php') ? $this->sortImports($text) : $text);
        }
        $this->components->info("Repository created at [packages/{$name->repository}].");
        $this->components->bulletList([
            "Use it in the application while you develop it with [composer config repositories.{$name->kebab} path packages/{$name->repository}] and [composer require {$name->package}:@dev].",
            "Add it to the panel with [->{$values['adds']}].",
            "Publish it from [{$values['repository']}], where its workflows run, and submit that to Packagist once. A tag [vX.Y.Z] there releases every language's package.",
        ]);
    }

    /** @param array<string, string> $values */
    private function fill(string $stub, array $values): string
    {
        return strtr($this->stub($stub), array_combine(array_map(fn (string $name): string => "{{ {$name} }}", array_keys($values)), $values));
    }

    private function stub(string $name): string
    {
        return $this->files->get($this->stubPath($name));
    }
}
