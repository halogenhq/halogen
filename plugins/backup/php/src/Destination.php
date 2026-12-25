<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Illuminate\Database\Eloquent\Collection;
use Spatie\Backup\Tasks\Monitor\BackupDestinationStatus;
use Spatie\Backup\Tasks\Monitor\HealthChecks\IsReachable;

/**
 * A backup's archives on a disk, as `backup:monitor` watches them.
 *
 * @phpstan-type Reading array{backup: string, disk: string, failures: list<class-string>, archives: list<array{path: string, size: int, made_at: int}>}
 */
final readonly class Destination
{
    /**
     * @param  list<class-string>  $failures  The checks that failed.
     * @param  list<array{path: string, size: int, made_at: int}>  $archives  The newest first.
     */
    private function __construct(
        public string $backup,
        public string $disk,
        public array $failures,
        public array $archives,
    ) {}

    /** Asks the disk. What it and the failed checks say goes to the log alone. */
    public static function read(BackupDestinationStatus $status): self
    {
        $destination = $status->backupDestination();
        $status->isHealthy();
        $failures = [];
        foreach ($status->getHealthCheckFailures() as $failure) {
            $check = $failure->healthCheck();
            $failures[] = $check::class;
            logger()->warning('A monitored backup destination fails a check.', [
                'backup' => $destination->backupName(),
                'disk' => $destination->diskName(),
                'check' => $check->name(),
                // The check's own message has the error's trace, whose arguments may hold the disk's keys.
                'message' => ($check instanceof IsReachable ? $destination->connectionError() : null)?->getMessage() ?? $failure->exception()->getMessage(),
            ]);
        }
        $archives = [];
        foreach ($destination->backups() as $backup) {
            $archives[] = ['path' => $backup->path(), 'size' => (int) $backup->sizeInBytes(), 'made_at' => (int) $backup->date()->timestamp];
        }

        return new self($destination->backupName(), $destination->diskName(), $failures, $archives);
    }

    /** @param Reading $reading */
    public static function of(array $reading): self
    {
        return new self(...$reading);
    }

    /** @return Reading */
    public function toArray(): array
    {
        return ['backup' => $this->backup, 'disk' => $this->disk, 'failures' => $this->failures, 'archives' => $this->archives];
    }

    public static function id(string $backup, string $disk): string
    {
        return "{$disk}:{$backup}";
    }

    public function isReachable(): bool
    {
        return ! in_array(IsReachable::class, $this->failures, true);
    }

    public function isHealthy(): bool
    {
        return $this->failures === [];
    }

    /** @return Collection<int, Archive> */
    public function archives(): Collection
    {
        return new Collection(array_map(fn (array $archive, int $position): Archive => new Archive([
            'archive_id' => Archive::idOf($this->disk, $archive['path']),
            'name' => basename($archive['path']),
            'backup' => $this->backup,
            'disk' => $this->disk,
            'size' => $archive['size'],
            'made_at' => $archive['made_at'],
            'is_newest' => $position === 0,
        ]), $this->archives, array_keys($this->archives)));
    }
}
