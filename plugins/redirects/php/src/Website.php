<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\PanelInfo;
use Illuminate\Database\Eloquent\Model;

/**
 * What the plugin's setters say of the website. Every panel shares it, and the first that has the plugin says it.
 *
 * @internal
 */
final class Website
{
    /** @var list<string> */
    public private(set) array $externalOrigins = [];

    /** @var list<string> */
    public private(set) array $ignoredPaths = [];

    public private(set) bool $hasMissingPages = false;

    private bool $isOpen = false;

    /** @var list<array{string|null, string}> The hosts and paths whose own 404s are no missing pages of the website. */
    private array $panels = [];

    /**
     * @param  list<string>  $externalOrigins
     * @param  list<string>  $ignoredPaths
     * @param  list<class-string<Model&HasLink>>  $owners
     */
    public function open(array $externalOrigins, array $ignoredPaths, bool $hasMissingPages, array $owners): void
    {
        if ($this->isOpen) {
            return;
        }
        [$this->externalOrigins, $this->ignoredPaths, $this->hasMissingPages, $this->isOpen] = [$externalOrigins, $ignoredPaths, $hasMissingPages, true];
        foreach ($owners as $owner) {
            $owner::updated(Renames::keep(...));
            $owner::deleted(Renames::forget(...));
        }
    }

    public function addPanel(PanelInfo $panel): void
    {
        // A panel at the root of the website's own host shares every path with the website.
        if ($panel->domain !== null || $panel->path !== '') {
            $this->panels[] = [$panel->domain, $panel->path === '' ? '' : "/{$panel->path}"];
        }
    }

    public function isPanel(string $host, string $path): bool
    {
        return array_any($this->panels, fn (array $panel): bool => ($panel[0] === null || $panel[0] === $host) && ($path === $panel[1] || str_starts_with($path, "{$panel[1]}/")));
    }
}
