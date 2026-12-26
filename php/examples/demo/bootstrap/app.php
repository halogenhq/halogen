<?php

declare(strict_types=1);

use Halogen\Redirects\Redirect;
use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Configuration\Exceptions;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Spatie\Health\Commands\RunHealthChecksCommand;
use Spatie\ScheduleMonitor\Models\MonitoredScheduledTaskLogItem;
use Symfony\Component\HttpKernel\Exception\NotFoundHttpException;

return Application::configure(basePath: dirname(__DIR__))
    ->withRouting(web: __DIR__.'/../routes/web.php', health: '/up')
    ->withSchedule(function (Schedule $schedule): void {
        // Covers that writers dropped and never saved, and the workbooks of the readers' addresses, leave the disk once stale.
        $schedule->command('halogen:prune')->hourly();
        $schedule->command(RunHealthChecksCommand::class)->everyMinute();
        $schedule->command('backup:clean')->daily()->at('01:00');
        $schedule->command('backup:run --isolated')->daily()->at('01:30');
        $schedule->command('backup:monitor')->daily()->at('09:00');
        // The monitor of the schedule keeps a month of its runs.
        $schedule->command('model:prune', ['--model' => MonitoredScheduledTaskLogItem::class])->daily()->at('02:00');
    })
    ->withMiddleware()
    ->withExceptions(function (Exceptions $exceptions): void {
        // The website has no page there, so it may be an old link. The panels answer their own addresses.
        $exceptions->render(fn (NotFoundHttpException $exception, Request $request): ?RedirectResponse => $request->isMethodCacheable() && ! $request->is('admin', 'admin/*', 'write', 'write/*')
            ? Redirect::answer($request)
            : null);
    })
    ->create();
