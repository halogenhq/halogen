<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Radio;

use Halogen\Dashboard;
use Halogen\Tests\Fixtures\Depot\Order;

final class RadioDashboard extends Dashboard
{
    public function slug(): string
    {
        return '';
    }

    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [ParcelFigures::make()->eager()->live(Order::class), ParcelTable::make()->poll(30)];
    }
}
