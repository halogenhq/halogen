<?php

declare(strict_types=1);

namespace Docs\Plugins\LowStock;

// #region panels/navigation/clusters-4
use Halogen\Dashboard;

final class LowStockDashboard extends Dashboard
{
    public function __construct(private readonly LowStock $plugin) {}

    public function ability(): string
    {
        return 'open-admin';
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    public function widgets(): array
    {
        return [LowStockCount::class];
    }
}
// #endregion panels/navigation/clusters-4
