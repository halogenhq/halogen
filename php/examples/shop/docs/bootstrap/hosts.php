<?php

declare(strict_types=1);

// #region users-and-access/tenant-pages/domains-3
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Configuration\Middleware;

return Application::configure(basePath: dirname(__DIR__))
    ->withRouting(health: '/up')
    ->withMiddleware(function (Middleware $middleware): void {
        $middleware->trustHosts(at: ['^(.+\.)?shop\.example\.com$'], subdomains: false);
    })
    ->withExceptions()
    ->create();
// #endregion users-and-access/tenant-pages/domains-3
