<?php

declare(strict_types=1);

namespace Docs\Tutorial\SetUp;

use Database\Seeders\TeamSeeder;
use Illuminate\Database\Seeder;

class DatabaseSeeder extends Seeder
{
    // #region getting-started/tutorial/set-up-10
    public function run(): void
    {
        $this->call([TeamSeeder::class]);
    }
    // #endregion getting-started/tutorial/set-up-10
}
