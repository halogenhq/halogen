<?php

declare(strict_types=1);

namespace Docs\Plugins\LowStock;

// #region panels/navigation/clusters-4
use Halogen\Cluster;
use Halogen\Panel;
use Halogen\Plugin;

/** Lists the products that run low, in the cluster that the application chooses. */
final class LowStock implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public static function make(): self
    {
        return new self;
    }

    /** @param class-string<Cluster> $cluster */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    public function id(): string
    {
        return 'low-stock';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->pages([LowStockDashboard::class]);
    }
}
// #endregion panels/navigation/clusters-4
