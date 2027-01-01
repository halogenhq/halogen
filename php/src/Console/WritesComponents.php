<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\AssetModule;
use Halogen\RendererBundle;
use Illuminate\Support\Str;

/**
 * Writes a component of the host's and registers it in the module that the panel loads: for the panel's renderer, or with
 * `--element` as a custom element.
 *
 * @internal
 */
trait WritesComponents
{
    use NamesPanel, ReadsText, ResolvesStubs, WritesScripts;

    private const string TYPES = 'json2ts -i "resources/js/halogen/*.schema.json" -o resources/js/halogen --unreachableDefinitions';

    private const string TYPES_PACKAGE = 'json-schema-to-typescript';

    private ?RendererBundle $renderer = null;

    /** Whether the component can be written, which it says otherwise. */
    private function findsRenderer(): bool
    {
        // One process may run the command more than once.
        $this->renderer = null;
        if ($this->option('element')) {
            return true;
        }
        $this->renderer = $this->panel()?->renderer;
        if ($this->renderer === null) {
            $this->components->error("No panel has the ID [{$this->panelId()}]: name one with --panel, or write a custom element with --element.");
        }

        return $this->renderer !== null;
    }

    /** @return array{string, string} The component's file, and the schema of its props. */
    private function componentFiles(string $name, bool $isPage = false): array
    {
        $file = ($isPage ? 'pages/' : 'components/').Str::kebab($name);

        return [
            $this->renderer === null ? "public/halogen/{$file}.js" : "resources/js/halogen/{$file}.{$this->renderer->extension}",
            'resources/js/halogen/'.Str::kebab($name).'.schema.json',
        ];
    }

    private function writeComponent(string $name, string $kind): void
    {
        $isPage = $kind === 'page';
        [$component, $schema] = $this->componentFiles($name, $isPage);
        $kebab = Str::kebab($name);
        $values = [
            '{{ name }}' => $name,
            '{{ title }}' => Str::headline($name),
            '{{ kebab }}' => $kebab,
            // A custom element's name needs a hyphen.
            '{{ tag }}' => $tag = $isPage ? "app-{$kebab}-page" : "app-{$kebab}",
            '{{ props }}' => "{$name}Props",
            '{{ types }}' => "../../../resources/js/halogen/{$kebab}.schema",
        ];
        $this->put($schema, strtr($this->files->get($this->stubPath($isPage || $kind === 'hook' ? 'component.schema.json' : 'component.value.schema.json')), $values));
        $stub = match (true) {
            $this->renderer === null => $this->stubPath("element.{$kind}.js"),
            default => $this->rendererStub($this->renderer, ($isPage ? 'page.custom' : "component.{$kind}").".{$this->renderer->extension}"),
        };
        $this->put($component, strtr($this->files->get($stub), $values));
        $this->register($name, $tag, $component, $isPage);
    }

    private function register(string $name, string $tag, string $component, bool $isPage): void
    {
        [$module, $url] = $this->renderer === null
            ? ['public/halogen/elements.js', '/halogen/elements.js']
            : ['resources/js/halogen-extensions.ts', '/build/halogen-extensions/extensions.js'];
        $function = match (true) {
            $this->renderer === null => 'registerHalogenElement',
            $isPage => 'registerHalogenPage',
            default => 'registerHalogenComponent',
        };
        $import = './'.Str::after($component, dirname($module).'/');
        // Vite finds the extension of a script alone, and TypeScript refuses a script's in an import.
        $call = $this->renderer === null
            ? "{$function}('{$name}', '{$tag}', () => import('{$import}'));"
            : "{$function}('{$name}', () => import('".preg_replace('/\.[jt]sx?$/D', '', $import)."'));";
        $path = $this->laravel->basePath($module);
        $isNew = ! $this->files->exists($path);
        $source = $this->files->get($isNew ? $this->stubPath($this->renderer === null ? 'elements.js' : 'extensions.ts') : $path);
        if (! str_contains($source, $call)) {
            $this->put($module, ModuleSource::register($source, $function, $call));
        }
        if ($this->renderer !== null) {
            $isNew ? $this->writeBuild($this->renderer, $module) : $this->writeScripts(['types:halogen' => self::TYPES], null, [self::TYPES_PACKAGE]);
        }
        $types = $this->renderer === null ? 'npx --package '.self::TYPES_PACKAGE.' '.self::TYPES : 'npm run types:halogen';
        $this->components->bulletList([
            ...($this->loads($url, $isPage ? 'pages' : 'components', $name) ? [] : ["Load the module with [->assetModules([AssetModule::make('{$url}')->".($isPage ? 'pages' : 'components')."(['{$name}'])])] on the panel, or add ['{$name}'] to the one that loads it."]),
            'Describe the props in [resources/js/halogen/'.Str::kebab($name).".schema.json], from which [{$types}] writes their TypeScript, and check them in a test with [HalogenPage::assertCustomProps()].",
        ]);
    }

    /** Whether the panel's provider loads the module with the component or page, which it adds. */
    private function loads(string $url, string $list, string $name): bool
    {
        $provider = app_path('Providers/'.Str::studly($this->panelId()).'PanelProvider.php');
        $source = $this->files->exists($provider) ? $this->files->get($provider) : null;
        if ($source === null) {
            return false;
        }
        $isLoadedHere = str_contains($source, $url);
        $isLoadedElsewhere = ! $isLoadedHere && array_any($this->panel()->assetModules ?? [], fn (AssetModule $module): bool => $module->url === $url);
        // In a group or under another name, beside which an import of its own may not compile.
        $isImportedAnotherWay = ! str_contains($source, 'use '.AssetModule::class.';') && preg_match('/^use\s[^;]*\bAssetModule\b/m', $source) === 1;
        $edited = $isLoadedElsewhere || ! $isLoadedHere && $isImportedAnotherWay ? null : PanelSource::load($source, $url, $list, $name);
        if ($edited === null) {
            return false;
        }
        $this->files->put($provider, $isLoadedHere ? $edited : $this->sortImports(self::import($edited, AssetModule::class)));
        $this->components->info("[{$name}] listed in the panel's asset module in [".Str::after($provider, $this->laravel->basePath().DIRECTORY_SEPARATOR).'].');

        return true;
    }

    private function writeBuild(RendererBundle $renderer, string $entry): void
    {
        $config = $this->viteConfig($renderer, $entry, 'public/build/halogen-extensions', 'extensions.js', 'build:halogen', 'watch:halogen');
        if (! $this->files->exists($this->laravel->basePath('vite.halogen.config.ts'))) {
            $this->put('vite.halogen.config.ts', $config);
        }
        $build = 'vite build --config vite.halogen.config.ts';
        $this->writeScripts(
            ['build:halogen' => $build, 'watch:halogen' => "{$build} --watch", 'types:halogen' => self::TYPES],
            'build:halogen',
            [$renderer->package, ...ModuleSource::packages($config), self::TYPES_PACKAGE],
        );
    }
}
