<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Models\Publication;
use Illuminate\Database\Seeder;
use Illuminate\Support\Facades\File;
use Illuminate\Support\Facades\Storage;

final class PublicationSeeder extends Seeder
{
    use SeedsRecords;

    public function run(): void
    {
        Storage::disk('public')->put('publications/forge.svg', File::get(base_path('../../../examples/forge/media/publications/forge.svg')));
        $forge = Publication::query()->create([
            'name' => 'The Forge',
            'slug' => 'forge',
            'tagline' => 'Software, made by the people who make it.',
            'logo' => 'publications/forge.svg',
            'color' => '#c9f31d',
            'created_at' => $this->at(-900, 9),
        ]);
        $anvil = Publication::query()->create([
            'name' => 'The Anvil',
            'slug' => 'anvil',
            'tagline' => 'Hardware and the code that runs on it.',
            'color' => '#c2410c',
            'created_at' => $this->at(-300, 9),
        ]);

        // The admins run every title without a row.
        foreach (['editor', 'author', 'contributor', 'moderator', 'viewer', 'invited'] as $name) {
            $forge->users()->attach($this->member("{$name}@example.com"));
        }
        foreach (['editor', 'moderator', 'viewer'] as $name) {
            $anvil->users()->attach($this->member("{$name}@example.com"));
        }
    }
}
