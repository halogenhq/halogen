<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Http\PackageFiles;
use InvalidArgumentException;

/**
 * An ES module that registers the components and pages of the host or of a plugin. Vite writes its manifest beside it.
 *
 * The host's is in the public directory, and the panel loads it before its first page. A plugin's comes with its package,
 * from which the panel serves it, and loads with the pages that show what it lists.
 */
final class AssetModule
{
    /**
     * @internal
     *
     * @var list<string>
     */
    public private(set) array $components = [];

    /**
     * @internal
     *
     * @var list<string>
     */
    public private(set) array $pages = [];

    /**
     * @internal
     *
     * @var list<string>
     */
    public private(set) array $stylesheets = [];

    /** @internal The renderer that the module is written for, or null for any. */
    public private(set) ?string $renderer = null;

    /** @internal */
    public private(set) ?int $schema = null;

    /** @internal The ID of the plugin that brought it. */
    public private(set) ?string $plugin = null;

    /** @param string|null $directory The package's, for a module that the panel serves. */
    private function __construct(public readonly string $url, public readonly ?string $directory = null) {}

    /** @param string $url Its path in the public directory, such as `/build/halogen-extensions/extensions.js`. */
    public static function make(string $url): self
    {
        return new self($url);
    }

    /**
     * A plugin's module, which the panel serves at `/vendor/{namespace}/{path}`, so that the application publishes nothing:
     *
     *     AssetModule::embedded('redirects', __DIR__.'/../dist', 'redirects.js')->schema(1)
     *
     * @param  string  $namespace  In kebab case, such as the plugin's ID. `halogen` and `halogen-*` are Halogen's.
     * @param  string  $directory  The package's built files, all of which a browser may read.
     */
    public static function embedded(string $namespace, string $directory, string $path): self
    {
        if (! PackageFiles::isNamespace($namespace)) {
            throw new InvalidArgumentException("The namespace [{$namespace}] isn't a plugin's: give one in kebab case, such as `redirects`, and not `halogen` or `halogen-*`.");
        }

        return new self("/vendor/{$namespace}/".ltrim($path, '/'), $directory);
    }

    /** @param string $id The renderer that the module is written for, such as `react`. One of custom elements runs on any. */
    public function renderer(string $id): self
    {
        $this->renderer = $id;

        return $this;
    }

    /** The version of the schema that the module was built for, which a plugin's has to name. */
    public function schema(int $version): self
    {
        $this->schema = $version;

        return $this;
    }

    /** @param list<string> $names What it registers for fields, columns, entries and layouts. */
    public function components(array $names): self
    {
        $this->components = [...$this->components, ...$names];

        return $this;
    }

    /** @param list<string> $names What it registers for custom pages. */
    public function pages(array $names): self
    {
        $this->pages = [...$this->pages, ...$names];

        return $this;
    }

    /** @param list<string> $urls The paths of its stylesheets, which the page links after the panel's own. An embedded module's are of its directory. */
    public function stylesheets(array $urls): self
    {
        $this->stylesheets = [...$this->stylesheets, ...array_map(fn (string $url): string => $this->directory === null ? $url : "{$this->base()}/".ltrim($url, '/'), $urls)];

        return $this;
    }

    /** @internal */
    public function of(?string $plugin): self
    {
        $module = clone $this;
        $module->plugin = $plugin;

        return $module;
    }

    /** @internal A host's own may register icons and editor extensions too, which nothing lists. */
    public function isOnDemand(): bool
    {
        return $this->plugin !== null && ($this->components !== [] || $this->pages !== []);
    }

    /** @internal Where a URL of the module's is on the disk. */
    public function path(string $url): string
    {
        return $this->directory === null ? public_path($url) : $this->directory.substr($url, strlen($this->base()));
    }

    /** @internal */
    public function namespace(): string
    {
        return explode('/', $this->url)[2] ?? '';
    }

    /** @internal The URL of an embedded module's directory. */
    public function base(): string
    {
        return "/vendor/{$this->namespace()}";
    }
}
