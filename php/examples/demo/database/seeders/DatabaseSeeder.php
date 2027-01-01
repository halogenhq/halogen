<?php

declare(strict_types=1);

namespace Database\Seeders;

use Illuminate\Database\Seeder;

/** The same records, keys and order in each language's Forge, which the HTTP cases and the browser suite read. */
final class DatabaseSeeder extends Seeder
{
    public function run(): void
    {
        $this->call([
            StaffSeeder::class,
            PublicationSeeder::class,
            RoleSeeder::class,
            NewsroomSeeder::class,
            EventSeeder::class,
            AudienceSeeder::class,
            SettingsSeeder::class,
            MediaSeeder::class,
            HealthSeeder::class,
            OperationsSeeder::class,
            WebhookSeeder::class,
            ActivitySeeder::class,
        ]);
    }
}
