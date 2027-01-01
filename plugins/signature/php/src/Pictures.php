<?php

declare(strict_types=1);

namespace Halogen\Signature;

use Illuminate\Http\File;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use RuntimeException;

/**
 * Where the pictures of new signatures go. Each signature's row says where its own is.
 *
 * @internal
 */
final class Pictures
{
    public ?string $disk = null;

    public string $directory = 'signatures';

    public function disk(): string
    {
        return $this->disk ?? config()->string('filesystems.default');
    }

    /** @return string The picture's path on the disk. */
    public function store(File $picture): string
    {
        $path = Storage::disk($this->disk())->putFileAs($this->directory, $picture, Str::random(40).'.png');

        return is_string($path) ? $path : throw new RuntimeException("The disk [{$this->disk()}] didn't take the picture of a signature.");
    }
}
