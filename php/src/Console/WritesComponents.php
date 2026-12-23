<?php

declare(strict_types=1);

namespace Halogen\Console;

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
    use NamesPanel, ReadsText, ResolvesStubs;

    private ?RendererBundle $renderer = null;

    /** Whether the component can be written, which it says otherwise. */
    private function findsRenderer(): bool
    {
        if ($this->option('element')) {
            return true;
        }
        $this->renderer = $this->panel()?->renderer;
        if ($this->renderer === null) {
            $this->components->error("No panel has the ID [{$this->panelId()}]: name one with --panel, or write a custom element with --element.");
        }

        return $this->renderer !== null;
    }

    /** @param list<string> $paths Under the application's directory. */
    private function refusesExisting(array $paths): bool
    {
        $existing = $this->option('force') ? null : array_find($paths, fn (string $path): bool => $this->files->exists($this->laravel->basePath($path)));
        if ($existing !== null) {
            $this->components->error("[{$existing}] already exists.");
        }

        return $existing !== null;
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
        // Vite finds the file without its extension, as the renderer's own imports leave it out.
        $call = $this->renderer === null
            ? "{$function}('{$name}', '{$tag}', () => import('{$import}'));"
            : "{$function}('{$name}', () => import('".Str::beforeLast($import, '.')."'));";
        $path = $this->laravel->basePath($module);
        $isNew = ! $this->files->exists($path);
        $source = $this->files->get($isNew ? $this->stubPath($this->renderer === null ? 'elements.js' : 'extensions.ts') : $path);
        if (! str_contains($source, $call)) {
            $this->put($module, ModuleSource::register($source, $function, $call));
        }
        if ($isNew && $this->renderer !== null) {
            $this->writeBuild($this->renderer, $module);
        }
        $this->components->bulletList([
            "Load the module with [->assetModules([AssetModule::make('{$url}')->".($isPage ? 'pages' : 'components')."(['{$name}'])])] on the panel, or add ['{$name}'] to the one that loads it.",
            'Describe the props in [resources/js/halogen/'.Str::kebab($name).".schema.json], from which [npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen --unreachableDefinitions] writes their TypeScript, and check them in a test with [HalogenPage::assertCustomProps()].",
        ]);
    }

    private function writeBuild(RendererBundle $renderer, string $entry): void
    {
        $config = strtr($this->files->get($this->rendererStub($renderer, 'extensions.vite.config')), [
            '{{ external }}' => implode(', ', array_map(fn (string $specifier): string => "'{$specifier}'", array_keys($renderer->shared()))),
            '{{ entry }}' => $entry,
            '{{ out_dir }}' => 'public/build/halogen-extensions',
            '{{ file_name }}' => 'extensions.js',
            '{{ build_script }}' => 'build:halogen',
            '{{ watch_script }}' => 'watch:halogen',
        ]);
        if (! $this->files->exists($this->laravel->basePath('vite.halogen.config.ts'))) {
            $this->put('vite.halogen.config.ts', $config);
        }
        $package = $this->laravel->basePath('package.json');
        $manifest = $this->files->exists($package) ? $this->files->get($package) : null;
        $build = 'vite build --config vite.halogen.config.ts';
        $scripts = PackageScripts::add($manifest, ['build:halogen' => $build, 'watch:halogen' => "{$build} --watch"]);
        if ($scripts !== $manifest) {
            $this->put('package.json', $scripts);
        }
        $packages = implode(' ', array_unique([$renderer->package, ...ModuleSource::packages($config)]));
        $this->components->bulletList(["Install what the build needs with [npm install --save-dev {$packages}], and build the module with [npm run build:halogen]."]);
    }

    private function rendererStub(RendererBundle $renderer, string $name): string
    {
        $published = $this->laravel->basePath("stubs/halogen/{$name}.stub");

        return $this->files->exists($published) ? $published : "{$renderer->stubs}/{$name}.stub";
    }

    private function put(string $path, string $contents): void
    {
        $full = $this->laravel->basePath($path);
        $verb = $this->files->exists($full) ? 'updated' : 'created';
        $this->files->ensureDirectoryExists(dirname($full));
        $this->files->put($full, $contents);
        $this->components->info("[{$path}] {$verb}.");
    }
}
