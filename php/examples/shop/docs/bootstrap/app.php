<?php

declare(strict_types=1);

// #region test-and-deploy/deployment/3
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Configuration\Middleware;

return Application::configure(basePath: dirname(__DIR__))
    ->withRouting(health: '/up')
    ->withMiddleware(function (Middleware $middleware): void {
        $middleware->trustProxies(at: '10.0.0.0/8');
        $middleware->trustHosts(at: ['^shop\.example\.com$']);
    })
    ->withExceptions()
    ->create();
// #endregion test-and-deploy/deployment/3
