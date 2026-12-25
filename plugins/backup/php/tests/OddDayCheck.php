<?php

declare(strict_types=1);

namespace Halogen\Backup\Tests;

use Spatie\Backup\BackupDestination\BackupDestination;
use Spatie\Backup\Tasks\Monitor\HealthCheck;

/** A check of the application's own. */
final class OddDayCheck extends HealthCheck
{
    public function checkHealth(BackupDestination $backupDestination): void
    {
        $this->fail('own_check_42');
    }
}
