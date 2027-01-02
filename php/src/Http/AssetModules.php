<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\AssetModule;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\Schema\AssetModule as Schema;
use JsonException;

/**
 * The modules of the host and of the plugins, which the panel loads with the renderer's bundle.
 *
 * @internal
 */
final readonly class AssetModules
{
    /** @var list<AssetModule> Those that the panel's renderer runs. */
    private array $modules;

    public function __construct(private PanelDefinition $panel)
    {
        // Both would register the same names.
        $renderer = $panel->renderer?->id;
        $covered = array_map(fn (AssetModule $module): ?string => $module->plugin, array_filter($panel->assetModules, fn (AssetModule $module): bool => $module->renderer === $renderer));
        $this->modules = array_values(array_filter($panel->assetModules, fn (AssetModule $module): bool => $module->renderer === null
            ? $module->plugin === null || ! in_array($module->plugin, $covered, true)
            : $module->renderer === $renderer));
    }

    /** Changes with each file that a page loads. */
    public function version(): string
    {
        $hashes = [];
        foreach ($this->modules as $module) {
            foreach ([$module->url, ...$module->stylesheets] as $url) {
                $hashes[] = PublicFile::hash($module->path($url));
            }
            if (is_file(self::manifestPath($module))) {
                $hashes[] = PublicFile::hash(self::manifestPath($module));
            }
        }

        return $hashes === [] ? '' : hash('xxh64', implode($hashes));
    }

    /** @return list<Schema> */
    public function schemas(): array
    {
        return array_map(function (AssetModule $module): Schema {
            $url = self::versionedUrl($module, $module->url);

            return $module->isOnDemand() ? new Schema($url, $module->components, $module->pages, self::stylesheetsOf($module)) : new Schema($url);
        }, $this->modules);
    }

    /** @return list<string> Each module that the page shows, with the chunks that it imports as it runs. */
    public function preloads(ShownComponents $shown): array
    {
        $urls = [];
        foreach ($this->shown($shown) as $module) {
            $urls[] = self::versionedUrl($module, $module->url);
            foreach (self::chunks($module) as $url) {
                $urls[] = $module->directory === null ? PublicFile::url($url) : self::versionedUrl($module, $url);
            }
        }

        return $urls;
    }

    /** @return list<string> */
    public function stylesheets(ShownComponents $shown): array
    {
        return array_merge([], ...array_map(self::stylesheetsOf(...), $this->shown($shown)));
    }

    /** @return list<string> Those of every module, as files. */
    public function stylesheetPaths(): array
    {
        return array_merge([], ...array_map(fn (AssetModule $module): array => array_map($module->path(...), $module->stylesheets), $this->modules));
    }

    /** Whether a later page may bring a module of its own. */
    public function hasOnDemand(): bool
    {
        return array_any($this->modules, fn (AssetModule $module): bool => $module->isOnDemand());
    }

    /**
     * The chunks of the plugins' modules at their content's URLs, since a plugin's build may name one the same each time.
     *
     * @return array<string, string>
     */
    public function imports(): array
    {
        $imports = [];
        foreach ($this->modules as $module) {
            foreach ($module->directory === null ? [] : self::chunks($module, isDynamic: true) as $url) {
                $imports[PublicFile::url($url)] = self::versionedUrl($module, $url);
            }
        }

        return $imports;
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
        foreach ($this->panel->assetModules as $module) {
            array_push($problems, ...$this->problemsOf($module));
        }
        foreach ($this->modules as $module) {
            foreach ([...$module->components, ...$module->pages] as $name) {
                if (($listed[$name] ?? $module->url) !== $module->url) {
                    $problems[] = "assetModules(): [{$module->url}] lists [{$name}], which [{$listed[$name]}] lists too. Keep one.";
                }
                $listed[$name] = $module->url;
            }
        }

        return $problems;
    }

    /** @return list<string> */
    private function problemsOf(AssetModule $module): array
    {
        $at = "assetModules(): [{$module->url}]";
        $renderer = $this->panel->renderer?->id;
        $problems = [];
        foreach ([$module->url, ...$module->stylesheets] as $url) {
            $problem = match (true) {
                preg_match('~^/(?!/)[^?#]+$~D', $url) !== 1 => 'is no path of the public directory, such as `/build/halogen-extensions/extensions.js`.',
                $module->directory !== null && (new PackageFiles($module->directory))->serve(substr($url, strlen($module->base()) + 1)) === null => "isn't a file that [{$module->directory}] serves. Ship the build with the package.",
                ! is_file($module->path($url)) => "isn't in the public directory. Build it first.",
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
        if ($module->plugin !== null && $module->schema === null) {
            $problems[] = "{$at} of the plugin [{$module->plugin}] doesn't say which version of the schema it was built for. Call schema(".Panel::SCHEMA.').';
        }
        if ($module->schema !== null && $module->schema !== Panel::SCHEMA) {
            $problems[] = "{$at} was built for version {$module->schema} of the schema, and this Halogen draws version ".Panel::SCHEMA.'. Build it again.';
        }
        if ($module->plugin === null && $module->renderer !== null && $module->renderer !== $renderer) {
            $problems[] = "{$at} is written for the renderer [{$module->renderer}], and [{$renderer}] draws the panel.";
        }

        return $problems;
    }

    private function manifestProblem(AssetModule $module): ?string
    {
        if (! is_file($module->path($module->url)) || ! is_file(self::manifestPath($module))) {
            return null;
        }
        try {
            $manifest = Manifest::read(self::manifestPath($module));
        } catch (JsonException) {
            return 'has a manifest.json beside it that is no JSON. Build it again.';
        }
        $entry = $manifest->entry(basename($module->url));
        if ($entry === null) {
            return "isn't an entry of the manifest.json beside it. Build it again.";
        }
        $missing = array_find($manifest->withImports($entry, isDynamic: true), fn (string $chunk): bool => ! is_file($module->path(dirname($module->url)."/{$chunk}")));

        return $missing === null ? null : "loads [{$missing}], which isn't there. Build it again.";
    }

    /** @return list<AssetModule> */
    private function shown(ShownComponents $shown): array
    {
        return array_values(array_filter($this->modules, fn (AssetModule $module): bool => ! $module->isOnDemand() || $shown->needs($module)));
    }

    /** @return list<string> The URLs of the chunks that the module imports. */
    private static function chunks(AssetModule $module, bool $isDynamic = false): array
    {
        $manifest = is_file(self::manifestPath($module)) ? Manifest::read(self::manifestPath($module)) : null;
        $entry = $manifest?->entry(basename($module->url));

        return $manifest === null || $entry === null ? [] : array_map(fn (string $chunk): string => dirname($module->url)."/{$chunk}", $manifest->withImports($entry, isDynamic: $isDynamic));
    }

    /** @return list<string> */
    private static function stylesheetsOf(AssetModule $module): array
    {
        return array_map(fn (string $url): string => self::versionedUrl($module, $url), $module->stylesheets);
    }

    private static function versionedUrl(AssetModule $module, string $url): string
    {
        return PublicFile::versionedUrl($url, $module->path($url));
    }

    private static function manifestPath(AssetModule $module): string
    {
        return $module->path(dirname($module->url).'/manifest.json');
    }
}
