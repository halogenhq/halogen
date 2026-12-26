<?php

declare(strict_types=1);

return [
    'disks' => [
        'backups' => [
            'driver' => 'local',
            'root' => storage_path('app/backups'),
            'throw' => true,
        ],
    ],
];
