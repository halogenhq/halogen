<?php

declare(strict_types=1);

namespace Docs\Tutorial\Orders;

use Database\Seeders\CatalogSeeder;
use Database\Seeders\SalesSeeder;
use Database\Seeders\TeamSeeder;
use Illuminate\Database\Seeder;

class DatabaseSeeder extends Seeder
{
    // #region getting-started/tutorial-orders/6
    public function run(): void
    {
        $this->call([TeamSeeder::class, CatalogSeeder::class, SalesSeeder::class]);
    }
    // #endregion getting-started/tutorial-orders/6
}
