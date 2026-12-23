<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Dashboard;

final class StockDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'see-stock';
    }

    public function widgets(): array
    {
        return [];
    }

    public function headerActions(): array
    {
        return [Recount::class];
    }
}
