<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Http\Bundle;
use Halogen\Renderer;
use Halogen\RendererBundle;
use Halogen\Schema\PageComponent;

/**
 * What the renderer contract has against a renderer's built bundle.
 *
 * @internal
 *
 * @phpstan-type Chunk array{file: string, isEntry?: bool}
 */
final readonly class RendererConformance
{
    // The version of `contract/v1`, which a bundle's build writes into its `version.json`.
    private const int SCHEMA_VERSION = 1;

    private RendererBundle $bundle;

    public function __construct(Renderer $renderer)
    {
        $this->bundle = $renderer->bundle();
    }

    /** @return list<string> */
    public function problems(): array
    {
        $shared = $this->bundle->shared();
        $missing = array_filter([...Bundle::FILES, ...array_values($shared)], fn (string $file): bool => ! $this->has($file));

        return [
            ...preg_match('/\A[A-Za-z0-9_-]+\z/', $this->bundle->id) === 1 ? [] : ["its ID [{$this->bundle->id}] is no plain name, which its vendor directory needs."],
            ...array_map(fn (string $file): string => "its bundle has no [{$file}].", array_values($missing)),
            ...$this->bundle->serverModule === null || is_file($this->bundle->serverModule) ? [] : ["it has no [{$this->bundle->serverModule}], its server module."],
            ...$this->versionProblems(),
            ...$this->manifestProblems($shared),
            ...$this->stubProblems(),
        ];
    }

    /** @return list<string> */
    private function versionProblems(): array
    {
        $version = $this->json('version.json')['schema'] ?? null;

        return match (true) {
            ! $this->has('version.json') || $version === self::SCHEMA_VERSION => [],
            is_int($version) => ["it was built for schema version {$version}, and this Halogen's is ".self::SCHEMA_VERSION.'.'],
            default => ['its [version.json] is not {"schema": N}, the schema version that its build writes.'],
        };
    }

    /**
     * @param  array<string, string>  $shared
     * @return list<string>
     */
    private function manifestProblems(array $shared): array
    {
        if (! $this->has('manifest.json')) {
            return [];
        }
        /** @var array<string, Chunk>|null $chunks */
        $chunks = $this->json('manifest.json');
        if ($chunks === null) {
            return ['its [manifest.json] is no Vite manifest.'];
        }
        $entries = array_column(array_filter($chunks, fn (array $chunk): bool => $chunk['isEntry'] ?? false), 'file');
        $problems = [];
        foreach (['the panel' => Bundle::ENTRY, ...$shared] as $of => $file) {
            if ($this->has($file) && ! in_array($file, $entries, true)) {
                $problems[] = "its manifest has no entry [{$file}], of [{$of}].";
            }
        }
        foreach (PageComponent::cases() as $page) {
            $key = Bundle::pageKey($this->bundle, $page->value);
            $file = $chunks[$key]['file'] ?? null;
            if ($file === null || ! $this->has($file)) {
                $problems[] = $file === null
                    ? "its manifest has no entry [{$key}], of the page [{$page->value}]."
                    : "its bundle has no [{$file}], the chunk of the page [{$page->value}].";
            }
        }

        return $problems;
    }

    /** @return list<string> */
    private function stubProblems(): array
    {
        $extension = $this->bundle->extension;
        $names = ["component.field.{$extension}", "component.column.{$extension}", "component.entry.{$extension}", "page.custom.{$extension}", 'extensions.vite.config', 'theme.css'];
        $missing = array_filter($names, fn (string $name): bool => ! is_file("{$this->bundle->stubs}/{$name}.stub"));

        return array_map(fn (string $name): string => "it has no [{$name}.stub].", array_values($missing));
    }

    private function has(string $file): bool
    {
        return is_file("{$this->bundle->directory}/{$file}");
    }

    /** @return array<mixed>|null */
    private function json(string $file): ?array
    {
        $decoded = $this->has($file) ? json_decode((string) file_get_contents("{$this->bundle->directory}/{$file}"), true) : null;

        return is_array($decoded) ? $decoded : null;
    }
}
