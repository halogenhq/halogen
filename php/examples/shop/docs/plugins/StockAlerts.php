<?php

declare(strict_types=1);

namespace App\Plugins;

use Halogen\Panel;
use Halogen\Plugin;

/** Shows an admin how many products run low, after the home dashboard's own widgets. */
final class StockAlerts implements Plugin
{
    private ?int $columns = null;

    public static function make(): self
    {
        return new self;
    }

    /** The count takes the whole width of the dashboard otherwise. */
    public function columnSpan(int $columns): self
    {
        $this->columns = $columns;

        return $this;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $count = LowStockCount::make()->visibleFor('view-stock-alerts');
        $panel->widgets([$this->columns === null ? $count : $count->columnSpan($this->columns)]);
    }
}
