<?php

declare(strict_types=1);

namespace Halogen\Redirects;

/** Files a page where the plugin's settings say, over every tenant's redirects. */
trait PlacedByPlugin
{
    public function navigationGroup(): ?string
    {
        return $this->plugin->navigationGroup;
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }
}
