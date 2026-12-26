<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Settings\PublicationSettings;
use Illuminate\Database\Seeder;

final class SettingsSeeder extends Seeder
{
    public function run(PublicationSettings $settings): void
    {
        $settings->fill([
            'tagline' => 'Software, written well.',
            'structured_data' => '{"@context":"https://schema.org","@type":"NewsMediaOrganization","name":"The Forge","url":"https://theforge.example"}',
        ])->save();
    }
}
