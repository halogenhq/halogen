<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Illuminate\Http\File;
use Spatie\MediaLibrary\MediaCollections\Filesystem;
use Spatie\MediaLibrary\MediaCollections\Models\Media;
use Spatie\MediaLibrary\MediaCollections\Models\Observers\MediaObserver;
use Symfony\Component\Mime\MimeTypes;

/** @internal */
final class Files
{
    // What a browser runs as a page of the application's origin.
    private const array ACTIVE = ['text/html', 'application/xhtml+xml', 'image/svg+xml', 'text/xml', 'application/xml', 'text/javascript', 'application/javascript'];

    // Without SVG, which may hold a script.
    private const array DRAWABLE = ['image/jpeg', 'image/png', 'image/gif', 'image/webp', 'image/avif', 'image/bmp'];

    /** @return class-string<Media> The one that `config/media-library.php` names. */
    public static function model(): string
    {
        $model = config('media-library.media_model');

        return is_string($model) && is_a($model, Media::class, true) ? $model : Media::class;
    }

    public static function isDrawable(Media $media): bool
    {
        return in_array($media->mime_type, self::DRAWABLE, true);
    }

    /**
     * Deletes the row, and its files once the transaction commits. Spatie's own delete takes the files at once, which a
     * rollback can't give back.
     */
    public static function delete(Media $media): bool
    {
        if ($media->deleteQuietly() !== true) {
            return false;
        }
        $observer = config('media-library.media_observer');
        $media->getConnection()->afterCommit(fn () => rescue(fn () => app(is_string($observer) ? $observer : MediaObserver::class)->deleted($media)));

        return true;
    }

    /** Removes what a save that rolled back wrote. */
    public static function remove(Media $media): void
    {
        app(Filesystem::class)->removeAllFiles($media);
    }

    /**
     * The name that the user gave the file. One that says a page or a script of a file that holds neither gets the extension
     * of what it holds, since a web server goes by the name.
     */
    public static function nameOf(string $name, File $file): string
    {
        $types = MimeTypes::getDefault()->getMimeTypes(strtolower(pathinfo($name, PATHINFO_EXTENSION)));
        if (array_intersect($types, self::ACTIVE) === [] || in_array($file->getMimeType(), self::ACTIVE, true)) {
            return $name;
        }

        return pathinfo($name, PATHINFO_FILENAME).'.'.($file->guessExtension() ?? 'bin');
    }
}
