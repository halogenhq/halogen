<?php

declare(strict_types=1);

return [
    'guards' => [
        // #region users-and-access/index/guard-1
        'employees' => [
            'driver' => 'sign-on',
            'provider' => 'users',
        ],
        // #endregion users-and-access/index/guard-1
    ],
];
