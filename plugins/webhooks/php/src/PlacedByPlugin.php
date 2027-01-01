<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

/** Files a page where the plugin's settings say. */
trait PlacedByPlugin
{
    public function __construct(private readonly Webhooks $plugin) {}

    public function navigationGroup(): ?string
    {
        if ($this->plugin->navigationGroup !== null || $this->plugin->cluster !== null) {
            return $this->plugin->navigationGroup;
        }

        return __('Webhooks');
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }
}
