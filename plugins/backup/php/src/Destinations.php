<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Carbon\CarbonImmutable;
use Illuminate\Contracts\Cache\Repository;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Date;
use Spatie\Backup\Config\Config;
use Spatie\Backup\Tasks\Monitor\BackupDestinationStatus;
use Spatie\Backup\Tasks\Monitor\BackupDestinationStatusFactory;

/**
 * The destinations that laravel-backup's `monitor_backups` names, and what the last runs left of them in the cache.
 *
 * @phpstan-import-type Reading from Destination
 */
final readonly class Destinations
{
    private const string READING = 'halogen-backup:reading';

    private const string UNHEALTHY = 'halogen-backup:unhealthy';

    private const string FAILED = 'halogen-backup:failed-at:';

    // A failure that names no disk is the whole run's.
    private const string WHOLE_RUN = '*';

    private const int DAYS = 30;

    public function __construct(private Repository $cache) {}

    /**
     * As they were within the last minute, since a disk may take a request for each archive.
     *
     * @return Collection<int, Destination>
     */
    public function all(): Collection
    {
        /** @var list<Reading> $readings */
        $readings = $this->cache->remember(self::READING, 60, fn (): array => $this->read()->map(fn (Destination $destination): array => $destination->toArray())->all());

        return collect($readings)->map(Destination::of(...));
    }

    /**
     * As the disks have them now.
     *
     * @return Collection<int, Destination>
     */
    public function read(): Collection
    {
        $destinations = BackupDestinationStatusFactory::createForMonitorConfig(app(Config::class)->monitoredBackups)
            ->unique(fn (BackupDestinationStatus $status): string => Destination::id($status->backupDestination()->backupName(), $status->backupDestination()->diskName()))
            ->values()
            ->map(Destination::read(...));
        $this->cache->put(self::UNHEALTHY, $destinations->reject->isHealthy()->map(fn (Destination $one): string => Destination::id($one->backup, $one->disk))->values()->all(), now()->addDays(self::DAYS));

        return $destinations;
    }

    public function forget(): void
    {
        $this->cache->forget(self::READING);
    }

    /** How many the page or `backup:monitor` last found unhealthy. */
    public function unhealthy(): int
    {
        return count($this->cache->get(self::UNHEALTHY, []));
    }

    public function found(string $backup, string $disk, bool $isHealthy): void
    {
        $id = Destination::id($backup, $disk);
        $others = array_values(array_diff($this->cache->get(self::UNHEALTHY, []), [$id]));
        $this->cache->put(self::UNHEALTHY, $isHealthy ? $others : [...$others, $id], now()->addDays(self::DAYS));
    }

    public function failed(?string $backup, ?string $disk): void
    {
        $this->cache->put(self::failedKey($backup, $disk), Date::now()->getTimestamp(), now()->addDays(self::DAYS));
    }

    public function succeeded(string $backup, string $disk): void
    {
        $this->cache->forget(self::failedKey($backup, $disk));
        $this->cache->forget(self::failedKey(null, null));
        $this->forget();
    }

    /** When the last run failed on the destination, or as a whole, until one succeeds. */
    public function failedAt(?Destination $destination = null): ?CarbonImmutable
    {
        $at = $this->cache->get(self::failedKey($destination?->backup, $destination?->disk));

        return $at === null ? null : CarbonImmutable::createFromTimestamp($at);
    }

    private static function failedKey(?string $backup, ?string $disk): string
    {
        return self::FAILED.($backup === null || $disk === null ? self::WHOLE_RUN : Destination::id($backup, $disk));
    }
}
