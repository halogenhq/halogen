<?php

declare(strict_types=1);

namespace Database\Seeders;

use Illuminate\Database\Seeder;
use Illuminate\Http\File;
use Illuminate\Support\Facades\Storage;
use Symfony\Component\Finder\Finder;

/** The files that the records name. The covers are licensed, so they stay off the public disk. */
final class MediaSeeder extends Seeder
{
    private const array DISKS = ['avatars' => 'public', 'covers' => 'local', 'slides' => 'public', 'venues' => 'public'];

    public function run(): void
    {
        foreach (self::DISKS as $directory => $disk) {
            foreach (Finder::create()->files()->in(__DIR__."/media/{$directory}") as $file) {
                Storage::disk($disk)->putFileAs($directory, new File($file->getPathname()), $file->getFilename());
            }
        }
    }
}
