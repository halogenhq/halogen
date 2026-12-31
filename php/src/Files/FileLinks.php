<?php

declare(strict_types=1);

namespace Halogen\Files;

use Carbon\CarbonInterface;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\FileDetails;
use Halogen\Schema\FileViewer;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Support\Facades\URL;
use League\Flysystem\FilesystemException;
use League\Flysystem\PathTraversalDetected;
use Throwable;

/**
 * The URLs of a stored file. Each is a grant to whoever holds it, so ask `RecordFiles`, which checks who may have one.
 *
 * @internal
 */
#[Scoped]
final readonly class FileLinks
{
    private const int LIFETIME_MINUTES = 30;

    private const int STEP_MINUTES = 5;

    public function __construct(private PanelDefinition $panel) {}

    public function url(FileStorage $storage, string $path): string
    {
        return $storage->isPublic() ? $storage->disk()->url($path) : $this->signed('file', $storage, $path, basename($path));
    }

    public function downloadUrl(FileStorage $storage, string $path, ?string $name): string
    {
        return $this->signed('download', $storage, $path, self::named($path, $name));
    }

    /** What the browser may know of the file. One that the disk lacks has its name alone, and one that it can't read only downloads. */
    public function details(FileStorage $storage, string $path, ?string $name = null): FileDetails
    {
        $name = self::named($path, $name);
        $type = $size = null;
        try {
            [$size, $head] = self::read($storage->disk(), $path);
            $type = FileType::of($head);
        } catch (PathTraversalDetected) {
            return new FileDetails($name);
        } catch (Throwable $unreadable) {
            if (self::isMissing($storage->disk(), $path)) {
                return new FileDetails($name);
            }
            report($unreadable);
        }

        return new FileDetails(
            $name,
            // Before the links are signed, so that no page counts on one that is over.
            expiresAt: (int) self::end()->getTimestamp(),
            downloadUrl: $this->downloadUrl($storage, $path, $name),
            size: $size ?? Absent::Property,
            type: $type->mimeType ?? Absent::Property,
            url: $type === null ? Absent::Property : $this->signed($type->viewer === FileViewer::Pdf ? 'pdf' : 'file', $storage, $path, $name),
            viewer: $type->viewer ?? Absent::Property,
        );
    }

    /**
     * When a link that is signed now ends. It is a multiple of five minutes, so a page that loads again gets the links that
     * it has, and the browser keeps their images.
     */
    public static function end(): CarbonInterface
    {
        return now()->addMinutes(self::LIFETIME_MINUTES + self::STEP_MINUTES)->floorMinutes(self::STEP_MINUTES);
    }

    /** @throws FilesystemException */
    public static function head(FileStorage $storage, string $path): string
    {
        $stream = $storage->disk()->readStream($path);
        if ($stream === null) {
            return '';
        }
        $head = (string) stream_get_contents($stream, FileType::HEAD);
        fclose($stream);

        return $head;
    }

    /**
     * In one read, since each question to a bucket is a request.
     *
     * @return array{int, string} The size and the first bytes.
     *
     * @throws FilesystemException
     */
    private static function read(FilesystemAdapter $disk, string $path): array
    {
        // Laravel's own `readStream()` reports a missing file, on a disk that is told to.
        $stream = $disk->getDriver()->readStream($path);
        $head = (string) stream_get_contents($stream, FileType::HEAD);
        // What comes from the network as it is read doesn't know its size.
        $size = stream_get_meta_data($stream)['seekable'] ? fstat($stream)['size'] ?? 0 : 0;
        fclose($stream);

        return [$size ?: $disk->size($path), $head];
    }

    private static function isMissing(FilesystemAdapter $disk, string $path): bool
    {
        try {
            return ! $disk->fileExists($path);
        } catch (Throwable) {
            return false;
        }
    }

    private function signed(string $as, FileStorage $storage, string $path, string $name): string
    {
        // A panel without pages has no route for it, and its programs get no link.
        if ($this->panel->renderer === null) {
            return '';
        }

        return URL::temporarySignedRoute(
            "halogen.{$this->panel->id}.uploads.show",
            self::end(),
            ['as' => $as, 'disk' => $storage->name(), 'file' => $path, 'name' => $name],
            absolute: false,
        );
    }

    private static function named(string $path, ?string $name): string
    {
        return FileName::clean($name === null || trim($name) === '' ? basename($path) : $name);
    }
}
