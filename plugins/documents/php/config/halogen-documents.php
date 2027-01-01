<?php

declare(strict_types=1);

return [
    // A private disk, since a document holds the personal data of its record.
    'disk' => env('DOCUMENTS_DISK', 'local'),
];
