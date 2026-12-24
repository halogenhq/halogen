<?php

declare(strict_types=1);

namespace Docs\Tutorial\Catalog;

use Database\Seeders\CatalogSeeder;
use Database\Seeders\TeamSeeder;
use Illuminate\Database\Seeder;

class DatabaseSeeder extends Seeder
{
    // #region getting-started/tutorial/products-7
    public function run(): void
    {
        $this->call([TeamSeeder::class, CatalogSeeder::class]);
    }
    // #endregion getting-started/tutorial/products-7
}
