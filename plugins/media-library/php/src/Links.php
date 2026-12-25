<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\Files\FileVisibility;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Facades\URL;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

/**
 * The URLs that a page shows of media. A private one works for half an hour.
 *
 * @internal
 */
final readonly class Links
{
    private const int LIFETIME_MINUTES = 30;

    /** @param FileVisibility|null $visibility Null for public on the disk of that name, and private on any other. */
    public function __construct(private ?FileVisibility $visibility = null) {}

    /** The conversion once it exists, else the original of an image that a browser draws. */
    public function preview(Media $media, ?string $conversion): ?string
    {
        return $conversion !== null && $media->hasGeneratedConversion($conversion) ? $this->url($media, $conversion) : $this->original($media);
    }

    public function original(Media $media): ?string
    {
        return Files::isDrawable($media) ? $this->url($media) : null;
    }

    private function url(Media $media, string $conversion = ''): string
    {
        $name = $conversion === '' ? $media->disk : ($media->conversions_disk ?: $media->disk);
        if ($this->visibility === FileVisibility::Public || $this->visibility === null && $name === 'public') {
            return $media->getUrl($conversion);
        }
        $expiration = now()->addMinutes(self::LIFETIME_MINUTES);
        $disk = Storage::disk($name);
        if ($disk->providesTemporaryUrls()) {
            return $media->getTemporaryUrl($expiration, $conversion);
        }

        return URL::temporarySignedRoute('media-library.files.show', $expiration, ['media' => $media->getKey(), ...($conversion === '' ? [] : ['conversion' => $conversion])]);
    }
}
