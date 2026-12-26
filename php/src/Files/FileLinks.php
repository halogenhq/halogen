<?php

declare(strict_types=1);

namespace Halogen\Files;

use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\FileDetails;
use Halogen\Schema\FileViewer;
use Illuminate\Container\Attributes\Scoped;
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
    public const int LIFETIME_MINUTES = 30;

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
            if (! $storage->disk()->fileExists($path)) {
                return new FileDetails($name);
            }
            $size = $storage->disk()->size($path);
            $type = FileType::of(self::head($storage, $path));
        } catch (PathTraversalDetected) {
            return new FileDetails($name);
        } catch (Throwable $unreadable) {
            report($unreadable);
        }

        return new FileDetails(
            $name,
            // Before the links are signed, so that no page counts on one that is over.
            expiresAt: (int) now()->addMinutes(self::LIFETIME_MINUTES)->getTimestamp(),
            downloadUrl: $this->downloadUrl($storage, $path, $name),
            size: $size ?? Absent::Property,
            type: $type->mimeType ?? Absent::Property,
            url: $type === null ? Absent::Property : $this->signed($type->viewer === FileViewer::Pdf ? 'pdf' : 'file', $storage, $path, $name),
            viewer: $type->viewer ?? Absent::Property,
        );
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

    private function signed(string $as, FileStorage $storage, string $path, string $name): string
    {
        return URL::temporarySignedRoute(
            "halogen.{$this->panel->id}.uploads.show",
            now()->addMinutes(self::LIFETIME_MINUTES),
            ['as' => $as, 'disk' => $storage->name(), 'file' => $path, 'name' => $name],
            absolute: false,
        );
    }

    private static function named(string $path, ?string $name): string
    {
        return FileName::clean($name === null || trim($name) === '' ? basename($path) : $name);
    }
}
