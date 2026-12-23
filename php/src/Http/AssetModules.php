<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\AssetModule;
use Halogen\PanelDefinition;
use Halogen\Schema\AssetModule as Schema;
use JsonException;
use RuntimeException;

/**
 * The host's own modules, which the panel loads with the renderer's bundle.
 *
 * @internal
 */
final readonly class AssetModules
{
    /** @var list<AssetModule> */
    private array $modules;

    public function __construct(PanelDefinition $panel)
    {
        $this->modules = $panel->assetModules;
    }

    /** Changes with each file that a page loads. */
    public function version(): string
    {
        $files = [];
        foreach ($this->modules as $module) {
            array_push($files, $module->url, ...$module->stylesheets);
            if (is_file($this->manifestPath($module))) {
                $files[] = $this->manifestUrl($module);
            }
        }

        return $files === [] ? '' : hash('xxh64', implode(array_map($this->hash(...), $files)));
    }

    /** @return list<Schema> */
    public function schemas(): array
    {
        return array_map(fn (AssetModule $module): Schema => new Schema($this->versionedUrl($module->url)), $this->modules);
    }

    /** @return list<string> Each module, with the chunks that it imports as it runs. */
    public function preloads(): array
    {
        $urls = [];
        foreach ($this->modules as $module) {
            $urls[] = $this->versionedUrl($module->url);
            $manifest = is_file($this->manifestPath($module)) ? Manifest::read($this->manifestPath($module)) : null;
            $entry = $manifest?->entry(basename($module->url));
            foreach ($manifest === null || $entry === null ? [] : $manifest->withImports($entry) as $chunk) {
                $urls[] = asset(dirname($module->url)."/{$chunk}");
            }
        }

        return $urls;
    }

    /** @return list<string> */
    public function stylesheets(): array
    {
        return array_map($this->versionedUrl(...), array_merge([], ...array_map(fn (AssetModule $module): array => $module->stylesheets, $this->modules)));
    }

    public function isEmpty(): bool
    {
        return $this->modules === [];
    }

    public function lists(string $component, bool $isPage = false): bool
    {
        return array_any($this->modules, fn (AssetModule $module): bool => in_array($component, $isPage ? $module->pages : $module->components, true));
    }

    /** @return list<string> */
    public function problems(): array
    {
        $problems = $listed = [];
        foreach ($this->modules as $module) {
            $at = "assetModules(): [{$module->url}]";
            foreach ([$module->url, ...$module->stylesheets] as $url) {
                $problem = match (true) {
                    preg_match('~^/(?!/)[^?#]+$~D', $url) !== 1 => 'is no path of the public directory, such as `/build/halogen-extensions/extensions.js`.',
                    ! is_file(public_path($url)) => "isn't in the public directory. Build it first.",
                    default => null,
                };
                if ($problem !== null) {
                    $problems[] = "assetModules(): [{$url}] {$problem}";
                }
            }
            $problem = $this->manifestProblem($module);
            if ($problem !== null) {
                $problems[] = "{$at} {$problem}";
            }
            foreach ([...$module->components, ...$module->pages] as $name) {
                if (($listed[$name] ?? $module->url) !== $module->url) {
                    $problems[] = "{$at} lists [{$name}], which [{$listed[$name]}] lists too. Keep one.";
                }
                $listed[$name] = $module->url;
            }
        }

        return $problems;
    }

    private function manifestProblem(AssetModule $module): ?string
    {
        if (! is_file(public_path($module->url)) || ! is_file($this->manifestPath($module))) {
            return null;
        }
        try {
            $manifest = Manifest::read($this->manifestPath($module));
        } catch (JsonException) {
            return 'has a manifest.json beside it that is no JSON. Build it again.';
        }
        $entry = $manifest->entry(basename($module->url));
        if ($entry === null) {
            return "isn't an entry of the manifest.json beside it. Build it again.";
        }
        $missing = array_find($manifest->withImports($entry, isDynamic: true), fn (string $chunk): bool => ! is_file(public_path(dirname($module->url)."/{$chunk}")));

        return $missing === null ? null : "loads [{$missing}], which isn't there. Build it again.";
    }

    private function versionedUrl(string $url): string
    {
        return asset($url).'?id='.$this->hash($url);
    }

    private function hash(string $url): string
    {
        $path = public_path($url);

        return is_file($path) ? (string) hash_file('xxh64', $path) : throw new RuntimeException("The panel's module [{$url}] isn't in the public directory. Build it first.");
    }

    private function manifestUrl(AssetModule $module): string
    {
        return dirname($module->url).'/manifest.json';
    }

    private function manifestPath(AssetModule $module): string
    {
        return public_path($this->manifestUrl($module));
    }
}
