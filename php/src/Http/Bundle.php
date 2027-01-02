<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Halogen\RendererBundle;
use Halogen\Schema\PageComponent;
use Illuminate\Support\Str;
use LogicException;
use RuntimeException;

/**
 * A renderer's built bundle as the panel serves it.
 *
 * @internal
 */
final class Bundle
{
    public const string ENTRY = 'app.js';

    // The files whose names don't change with their contents. The manifest names every other.
    public const array FILES = [self::ENTRY, 'app.css', 'fonts.css', 'manifest.json', 'version.json'];

    private Manifest $manifest {
        get => $this->manifest ??= Manifest::read("{$this->renderer->directory}/manifest.json");
    }

    private readonly RendererBundle $renderer;

    public function __construct(PanelDefinition $panel)
    {
        $this->renderer = $panel->renderer ?? throw new LogicException("The [{$panel->id}] panel is withoutUi(), and has no page to show.");
    }

    /** The key of a page's chunk in the manifest. */
    public static function pageKey(RendererBundle $renderer, string $component): string
    {
        return "{$renderer->pages}/".Str::after($component, 'Halogen/').".{$renderer->extension}";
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

    /**
     * The bare specifiers that a module of the host's leaves external, so that it runs on the panel's own copies.
     *
     * @return array<string, string>
     */
    public function sharedModules(): array
    {
        return array_map($this->versionedUrl(...), $this->renderer->shared());
    }

    // With no `?id=`, as the entry's own import resolves it, so that the browser fetches each chunk once.
    private function url(string $file): string
    {
        return PublicFile::url("vendor/halogen-{$this->renderer->id}/{$file}");
    }

    private function hash(string $file): string
    {
        return hash_file('xxh64', "{$this->renderer->directory}/{$file}")
            ?: throw new RuntimeException("The [{$this->renderer->id}] renderer's bundle has no [{$file}].");
    }

    /** @return list<string> */
    private function preloaded(string $component): array
    {
        $entry = $this->manifest->entry(self::ENTRY)
            ?? throw new RuntimeException("The [{$this->renderer->id}] renderer's manifest has no entry of [".self::ENTRY.'].');
        $files = $this->manifest->withImports($entry);

        // The error page's layout depends on whether the panel admits the user.
        return $component === PageComponent::Error->value ? $files : $this->withPage($component, $files);
    }

    /**
     * @param  list<string>  $files
     * @return list<string>
     */
    private function withPage(string $component, array $files): array
    {
        $page = $this->manifest->chunk(self::pageKey($this->renderer, $component));
        if ($page === null || in_array($page['file'], $files, true)) {
            return $files;
        }

        return $this->manifest->withImports($page, [...$files, $page['file']]);
    }
}
