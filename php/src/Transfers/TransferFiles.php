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
 * The files of queued exports, of imports and of actions' runs, which their users alone may read.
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
            throw new LogicException("The disk [{$this->storage->name()}] is public, and an export, an import or an action keeps its files where nobody else reads them.");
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
        abort_if(self::isExpired($panel, $id), 410, self::expired($panel));
    }

    public static function isExpired(PanelDefinition $panel, string $id): bool
    {
        return Ulid::fromString($id)->getDateTime() < Date::now()->subDays($panel->exportsRetention);
    }

    public static function expired(PanelDefinition $panel): string
    {
        return Catalog::current()->message('exports.expired', ['days' => $panel->exportsRetention]);
    }

    /** Whether the panel's own disk holds files of it, which actions leave there without a declaration that names the disk. */
    public static function hasAny(PanelDefinition $panel): bool
    {
        $storage = new FileStorage($panel->filesDisk);

        return $storage->problem() === null && $storage->disk()->directoryExists(Origin::directoryOf($panel->id));
    }

    /** @return int How many files of the panel it deleted. */
    public static function prune(PanelDefinition $panel, string $disk): int
    {
        $oldest = Date::now()->subDays($panel->exportsRetention)->getTimestamp();
        $files = (new FileStorage($disk))->disk();
        $stale = array_filter($files->allFiles(Origin::directoryOf($panel->id)), fn (string $path): bool => $files->lastModified($path) <= $oldest);
        if (! $files->delete(array_values($stale))) {
            throw new RuntimeException("The disk [{$disk}] kept files of exports, imports and actions that are past their time.");
        }

        return count($stale);
    }
}
