<?php

declare(strict_types=1);

namespace Halogen\Transfers;

use Halogen\Files\FileStorage;
use Halogen\Files\FileVisibility;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Str;
use LogicException;
use RuntimeException;
use Symfony\Component\Uid\Ulid;

/**
 * The files of queued exports and imports, which their users alone may read.
 *
 * @internal
 */
final readonly class TransferFiles
{
    private FileStorage $storage;

    public function __construct(PanelDefinition $panel, ?string $disk = null)
    {
        $this->storage = new FileStorage($disk ?? $panel->filesDisk);
        if ($this->storage->isPublic() && ! $panel->security->allowsPublicFilesDisk) {
            throw new LogicException("The disk [{$this->storage->name()}] is public, and an export or an import keeps its files where nobody else reads them.");
        }
    }

    public function disk(): FilesystemAdapter
    {
        return $this->storage->disk();
    }

    /** @param string|resource $contents */
    public function put(string $path, mixed $contents): void
    {
        if ($this->disk()->put($path, $contents, FileVisibility::Private->value) !== true) {
            throw new RuntimeException("[{$path}] could not be written to the disk [{$this->storage->name()}].");
        }
    }

    /** @return resource */
    public function read(string $path): mixed
    {
        return $this->disk()->readStream($path) ?? throw new RuntimeException("[{$path}] could not be read from the disk [{$this->storage->name()}].");
    }

    /** @return resource */
    public static function temporary(): mixed
    {
        return tmpfile() ?: throw new RuntimeException('PHP could not open a temporary file.');
    }

    /** Answers 410 for a file past the panel's `exportsRetention()`, whether it is deleted by then or not. */
    public static function refuseExpired(PanelDefinition $panel, string $id): void
    {
        abort_unless(Str::isUlid($id), 404);
        abort_if(
            Ulid::fromString($id)->getDateTime() < Date::now()->subDays($panel->exportsRetention),
            410,
            Catalog::current()->message('exports.expired', ['days' => $panel->exportsRetention]),
        );
    }

    /** @return int How many files of the panel it deleted. */
    public static function prune(PanelDefinition $panel, string $disk): int
    {
        $oldest = Date::now()->subDays($panel->exportsRetention)->getTimestamp();
        $files = (new FileStorage($disk))->disk();
        $stale = array_filter($files->allFiles(Origin::directoryOf($panel->id)), fn (string $path): bool => $files->lastModified($path) <= $oldest);
        if (! $files->delete(array_values($stale))) {
            throw new RuntimeException("The disk [{$disk}] kept files of exports and imports that are past their time.");
        }

        return count($stale);
    }
}
