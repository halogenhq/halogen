<?php

declare(strict_types=1);

use Halogen\Redirects\AnswerOldLinks;
use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Configuration\Middleware;
use Spatie\Health\Commands\RunHealthChecksCommand;
use Spatie\ScheduleMonitor\Models\MonitoredScheduledTaskLogItem;
use Spatie\WebhookClient\Models\WebhookCall;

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
        // The calls of the newsletter's provider, which name its readers, go after a month.
        $schedule->command('model:prune', ['--model' => WebhookCall::class])->daily();
    })
    ->withMiddleware(function (Middleware $middleware): void {
        // Where the website has no page, the address may be an old one.
        $middleware->append(AnswerOldLinks::class);
    })
    ->withExceptions()
    ->create();
