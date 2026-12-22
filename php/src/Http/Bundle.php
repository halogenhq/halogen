<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Halogen\RendererBundle;
use Halogen\Schema\PageComponent;
use Illuminate\Support\Str;
use RuntimeException;

/**
 * A renderer's built bundle as the panel serves it.
 *
 * @phpstan-type Chunk array{file: string, isEntry?: bool, imports?: list<string>}
 *
 * @internal
 */
final class Bundle
{
    private const string ENTRY = 'app.js';

    // The files whose names don't change with their contents. The manifest names every other.
    private const array FILES = [self::ENTRY, 'app.css', 'fonts.css', 'manifest.json', 'version.json'];

    /** @var array<string, Chunk> */
    private array $manifest {
        get => $this->manifest ??= $this->readManifest();
    }

    private readonly RendererBundle $renderer;

    public function __construct(PanelDefinition $panel)
    {
        $this->renderer = $panel->renderer;
    }

    public function version(): string
    {
        return hash('xxh64', implode(array_map($this->hash(...), self::FILES)));
    }

    /** At a URL that a browser may keep for good. */
    public function versionedUrl(string $file): string
    {
        return "{$this->url($file)}?id={$this->hash($file)}";
    }

    /**
     * What the first page loads before it paints: the chunks that the entry imports, the page's and those that it imports.
     *
     * @return list<string>
     */
    public function preloads(string $component): array
    {
        return array_map($this->url(...), $this->preloaded($component));
    }

    /**
     * What a visit to another page loads beyond that, for the browser to fetch once it is idle.
     *
     * @return list<string>
     */
    public function prefetches(string $component): array
    {
        $files = [];
        foreach (PageComponent::cases() as $page) {
            // No visit opens a guest's page, an OAuth client's or the error page, and a screen loads on intent.
            if ($page !== PageComponent::Error && ! Str::startsWith($page->value, ['Halogen/Auth/', 'Halogen/OAuth/', 'Halogen/Screens/'])) {
                $files = $this->withPage($page->value, $files);
            }
        }

        return array_map($this->url(...), array_values(array_diff($files, $this->preloaded($component))));
    }

    // With no `?id=`, as the entry's own import resolves it, so that the browser fetches each chunk once.
    private function url(string $file): string
    {
        return asset("vendor/halogen-{$this->renderer->id}/{$file}");
    }

    private function hash(string $file): string
    {
        return hash_file('xxh64', "{$this->renderer->directory}/{$file}")
            ?: throw new RuntimeException("The [{$this->renderer->id}] renderer's bundle has no [{$file}].");
    }

    /** @return list<string> */
    private function preloaded(string $component): array
    {
        $entry = array_find($this->manifest, fn (array $chunk): bool => ($chunk['isEntry'] ?? false) && $chunk['file'] === self::ENTRY)
            ?? throw new RuntimeException("The [{$this->renderer->id}] renderer's manifest has no entry of [".self::ENTRY.'].');
        $files = $this->withImports($entry, []);

        // The error page's layout depends on whether the panel admits the user.
        return $component === PageComponent::Error->value ? $files : $this->withPage($component, $files);
    }

    /**
     * @param  list<string>  $files
     * @return list<string>
     */
    private function withPage(string $component, array $files): array
    {
        $page = $this->manifest["{$this->renderer->pages}/".Str::after($component, 'Halogen/').".{$this->renderer->extension}"] ?? null;
        if ($page === null || in_array($page['file'], $files, true)) {
            return $files;
        }

        return $this->withImports($page, [...$files, $page['file']]);
    }

    /**
     * @param  Chunk  $chunk
     * @param  list<string>  $files
     * @return list<string>
     */
    private function withImports(array $chunk, array $files): array
    {
        foreach ($chunk['imports'] ?? [] as $key) {
            $imported = $this->manifest[$key] ?? null;
            // An entry loads at its versioned URL.
            if ($imported !== null && ! ($imported['isEntry'] ?? false) && ! in_array($imported['file'], $files, true)) {
                $files = $this->withImports($imported, [...$files, $imported['file']]);
            }
        }

        return $files;
    }

    /** @return array<string, Chunk> */
    private function readManifest(): array
    {
        /** @var array<string, Chunk> */
        return json_decode((string) file_get_contents("{$this->renderer->directory}/manifest.json"), true, flags: JSON_THROW_ON_ERROR);
    }
}
