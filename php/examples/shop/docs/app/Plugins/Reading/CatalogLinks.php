<?php

declare(strict_types=1);

namespace Docs\Plugins\Reading;

// #region extending/build-a-plugin/reference-2
use Halogen\Panel;
use Halogen\Plugin;
use Illuminate\Routing\Router;

final class CatalogLinks implements Plugin
{
    public private(set) ?string $group = null;

    public static function make(): self
    {
        return new self;
    }

    public function navigationGroup(string $label): self
    {
        $this->group = $label;

        return $this;
    }

    public function id(): string
    {
        return 'catalog-links';
    }

    public function schema(): int
    {
        return Panel::SCHEMA;
    }

    public function register(Panel $panel): void
    {
        $panel->authenticatedRoutes(fn (Router $router) => $router->get('catalog-links/group', ShowGroup::class));
    }
}
// #endregion extending/build-a-plugin/reference-2
