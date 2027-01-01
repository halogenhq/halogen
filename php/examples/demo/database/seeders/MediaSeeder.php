<?php

declare(strict_types=1);

namespace Database\Seeders;

use Illuminate\Database\Seeder;
use Illuminate\Http\File;
use Illuminate\Support\Facades\Storage;
use Symfony\Component\Finder\Finder;

/** The files that the records name. The covers are licensed and the signatures are personal, so they stay off the public disk. */
final class MediaSeeder extends Seeder
{
    private const array DISKS = ['avatars' => 'public', 'covers' => 'local', 'signatures' => 'local', 'slides' => 'public', 'venues' => 'public'];

    /** The photos of a write-up of the Hanoi meetup that never ran, which wait in the Media library for an editor. */
    private const array ARTICLE_IMAGES = ['hanoi-meetup-room.jpg' => 'venues/hanoi-1.jpg', 'hanoi-meetup-crowd.jpg' => 'venues/hanoi-2.jpg'];

    public function run(): void
    {
        foreach (self::DISKS as $directory => $disk) {
            foreach (Finder::create()->files()->in(base_path("../../../examples/forge/media/{$directory}")) as $file) {
                Storage::disk($disk)->putFileAs($directory, new File($file->getPathname()), $file->getFilename());
            }
        }
        foreach (self::ARTICLE_IMAGES as $name => $photo) {
            Storage::disk('local')->putFileAs('posts', new File(base_path("../../../examples/forge/media/{$photo}")), $name);
        }
    }
}
