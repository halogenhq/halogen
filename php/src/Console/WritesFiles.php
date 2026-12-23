<?php

declare(strict_types=1);

namespace Halogen\Console;

use Halogen\RendererBundle;

/** @internal */
trait WritesFiles
{
    /** @param list<string> $paths Under the application's directory. */
    private function refusesExisting(array $paths): bool
    {
        $isForced = $this->hasOption('force') && $this->option('force');
        $existing = $isForced ? null : array_find($paths, fn (string $path): bool => $this->files->exists($this->laravel->basePath($path)));
        if ($existing !== null) {
            $this->components->error("[{$existing}] already exists.");
        }

        return $existing !== null;
    }

    private function rendererStub(RendererBundle $renderer, string $name): string
    {
        $published = $this->laravel->basePath("stubs/halogen/{$name}.stub");

        return $this->files->exists($published) ? $published : "{$renderer->stubs}/{$name}.stub";
    }

    /** The configuration that builds a module with what the panel shares left out. */
    private function viteConfig(RendererBundle $renderer, string $entry, string $directory, string $file, string $build, string $watch): string
    {
        return strtr($this->files->get($this->rendererStub($renderer, 'extensions.vite.config')), [
            '{{ external }}' => implode(', ', array_map(fn (string $specifier): string => "'{$specifier}'", array_keys($renderer->shared()))),
            '{{ entry }}' => $entry,
            '{{ out_dir }}' => $directory,
            '{{ file_name }}' => $file,
            '{{ build_script }}' => $build,
            '{{ watch_script }}' => $watch,
        ]);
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
