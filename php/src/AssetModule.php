<?php

declare(strict_types=1);

namespace Halogen;

/**
 * An ES module of the public directory that registers the host's components and pages, which the panel loads before its
 * first page. Vite writes its manifest beside it.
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

    private function __construct(public readonly string $url) {}

    /** @param string $url Its path in the public directory, such as `/build/halogen-extensions/extensions.js`. */
    public static function make(string $url): self
    {
        return new self($url);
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

    /** @param list<string> $urls The paths of its stylesheets, which the page links after the panel's own. */
    public function stylesheets(array $urls): self
    {
        $this->stylesheets = [...$this->stylesheets, ...$urls];

        return $this;
    }
}
