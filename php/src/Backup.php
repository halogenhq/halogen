<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Halogen\Cluster;
use Halogen\Panel;
use Halogen\Plugin;

/**
 * Shows the backups that laravel-backup makes. The application's gate says who sees them, as `viewBackups`, who makes and
 * deletes them, as `manageBackups`, and who downloads one, as `downloadBackups`.
 */
final class Backup implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    /** In seconds. */
    public private(set) int $timeout = 6 * 3600;

    public static function make(): self
    {
        return new self;
    }

    /** @param class-string<Cluster> $cluster Holds the page. */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    /** How long Back up now may take, in place of six hours. The queue connection's `retry_after` has to be longer. */
    public function timeout(int $seconds): self
    {
        $this->timeout = $seconds;

        return $this;
    }

    public function id(): string
    {
        return 'backup';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->resources([ArchiveResource::class]);
    }
}
