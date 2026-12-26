<?php

declare(strict_types=1);

use Spatie\Backup\Tasks\Monitor\HealthChecks\MaximumAgeInDays;
use Spatie\Backup\Tasks\Monitor\HealthChecks\MaximumStorageInMegabytes;

return [
    'backup' => [
        'name' => 'the-forge',
        'source' => [
            'files' => [
                // The private disk holds what waits for a save and the subscribers' workbooks, which leave it within days.
                'include' => [storage_path('app/public')],
                'exclude' => [],
                'relative_path' => null,
            ],
            'databases' => [env('DB_CONNECTION', 'sqlite')],
        ],
        'destination' => ['disks' => ['backups']],
    ],
    'monitor_backups' => [
        [
            'name' => 'the-forge',
            'disks' => ['backups'],
            'health_checks' => [MaximumAgeInDays::class => 1, MaximumStorageInMegabytes::class => 5000],
        ],
    ],
];
