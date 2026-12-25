<?php

declare(strict_types=1);

use Halogen\Redirects\Redirect;
use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Configuration\Exceptions;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;

return Application::configure(basePath: dirname(__DIR__))
    ->withRouting(web: __DIR__.'/../routes/web.php', health: '/up')
    ->withSchedule(fn (Schedule $schedule) => $schedule->command('halogen:prune')->daily())
    ->withMiddleware()
    ->withExceptions(function (Exceptions $exceptions): void {
        // The website has no page there, so it may be an old link. The panels answer their own addresses.
        $exceptions->render(fn (NotFoundHttpException $exception, Request $request): ?RedirectResponse => $request->isMethodCacheable() && ! $request->is('admin', 'admin/*', 'write', 'write/*')
            ? Redirect::answer($request)
            : null);
    })
    ->create();
