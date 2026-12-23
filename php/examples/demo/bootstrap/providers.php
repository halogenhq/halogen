<?php

declare(strict_types=1);

use App\Providers\AdminPanelProvider;
use App\Providers\AppServiceProvider;
use App\Providers\WritePanelProvider;

return [
    AppServiceProvider::class,
    AdminPanelProvider::class,
    WritePanelProvider::class,
];
