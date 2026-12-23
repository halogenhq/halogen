<?php

declare(strict_types=1);

namespace Database\Seeders;

use Illuminate\Database\Seeder;

/** The same store in each language's Shop, which the HTTP cases and the docs read. */
final class DatabaseSeeder extends Seeder
{
    public function run(): void
    {
        $this->call([TeamSeeder::class, CatalogSeeder::class, SalesSeeder::class]);
    }
}
