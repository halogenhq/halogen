<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Carbon\CarbonImmutable;
use Cron\CronExpression;
use DateTimeInterface;
use Illuminate\Database\Eloquent\Model;
use Spatie\ScheduleMonitor\Models\MonitoredScheduledTask;

/**
 * A task of the application's schedule, with what the schedule monitor recorded of it.
 *
 * @property string $name
 * @property string $expression
 * @property TaskHealth $health
 * @property CarbonImmutable|null $last_finished_at
 * @property CarbonImmutable|null $next_due_at
 * @property array<mixed> $runs The newest, on the task's own page alone. Each is a `ScheduledRun`.
 */
final class ScheduledTask extends Model
{
    public $incrementing = false;

    protected $primaryKey = 'name';

    protected $keyType = 'string';

    protected $guarded = [];

    public static function monitored(MonitoredScheduledTask $task): self
    {
        return new self([
            'name' => $task->getAttribute('name'),
            'expression' => $task->getAttribute('cron_expression'),
            'health' => self::health($task),
            'last_finished_at' => $task->getAttribute('last_finished_at'),
            'next_due_at' => self::dueAfter($task, now()),
        ]);
    }

    public static function notSynced(string $name, string $expression): self
    {
        return new self(['name' => $name, 'expression' => $expression, 'health' => TaskHealth::NotSynced]);
    }

    // By the rules of the monitor's own `schedule-monitor:list`, which reads the schedule that only the console has.
    private static function health(MonitoredScheduledTask $task): TaskHealth
    {
        [$started, $finished, $failed] = [$task->getAttribute('last_started_at'), $task->getAttribute('last_finished_at'), $task->getAttribute('last_failed_at')];
        $due = self::dueAfter($task, $finished ?? $task->getAttribute('created_at')->subSecond());

        return match (true) {
            $failed !== null && ($started === null || $failed->gt($started->copy()->subSecond())) => TaskHealth::Failed,
            $due->addMinutes($task->getAttribute('grace_time_in_minutes'))->isPast() => TaskHealth::Late,
            $started !== null && ($finished === null || $started->gt($finished)) => TaskHealth::Running,
            default => TaskHealth::Healthy,
        };
    }

    private static function dueAfter(MonitoredScheduledTask $task, DateTimeInterface $at): CarbonImmutable
    {
        return CarbonImmutable::instance((new CronExpression($task->getAttribute('cron_expression')))->getNextRunDate($at, timeZone: $task->getAttribute('timezone') ?: null));
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['health' => TaskHealth::class, 'last_finished_at' => 'immutable_datetime', 'next_due_at' => 'immutable_datetime', 'runs' => 'array'];
    }
}
