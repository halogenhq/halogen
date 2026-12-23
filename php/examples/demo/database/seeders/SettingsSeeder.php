<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Models\PublicationSettings;
use Illuminate\Database\Seeder;

final class SettingsSeeder extends Seeder
{
    public function run(): void
    {
        PublicationSettings::query()->forceCreate([
            'tagline' => 'Software, written well.',
            'structured_data' => '{"@context":"https://schema.org","@type":"NewsMediaOrganization","name":"The Forge","url":"https://theforge.example"}',
            'lock_version' => 1,
        ]);
    }
}
