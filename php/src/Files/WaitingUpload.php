<?php

declare(strict_types=1);

namespace Halogen\Files;

use Illuminate\Filesystem\LocalFilesystemAdapter;
use Illuminate\Http\File;
use RuntimeException;

/**
 * An upload that no save has taken yet.
 *
 * @internal
 */
final class WaitingUpload
{
    /** @var resource|null A copy of a remote disk's file, which PHP deletes as it closes. */
    private $copy = null;

    public function __construct(private readonly FileStorage $storage, private readonly string $path, public readonly string $name) {}

    public function exists(): bool
    {
        return $this->storage->disk()->fileExists($this->path);
    }

    /** The file as PHP reads its size and its type. */
    public function file(): File
    {
        $disk = $this->storage->disk();
        if ($disk instanceof LocalFilesystemAdapter) {
            return new File($disk->path($this->path));
        }
        if ($this->copy === null) {
            $stream = $disk->readStream($this->path);
            $copy = tmpfile();
            if ($stream === null || $copy === false || stream_copy_to_stream($stream, $copy) === false) {
                throw new RuntimeException('An upload that waits for its save could not be read.');
            }
            fclose($stream);
            fflush($copy);
            $this->copy = $copy;
        }

        return new File(stream_get_meta_data($this->copy)['uri'] ?? '');
    }

    public function delete(): void
    {
        $this->storage->disk()->delete($this->path);
    }
}
