<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Carbon\CarbonImmutable;
use Halogen\Action\Input;
use Spatie\ScheduleMonitor\Models\MonitoredScheduledTaskLogItem;

/** A run of a scheduled task, without its output, which may hold a secret. */
final readonly class ScheduledRun implements Input
{
    public function __construct(
        public RunOutcome $outcome,
        public CarbonImmutable $started_at,
        public ?string $took,
        public ?int $exit_code,
        public ?string $error,
    ) {}

    /** @param string|null $reason Why it failed, which the monitor logs apart. */
    public static function logged(MonitoredScheduledTaskLogItem $item, ?string $reason): self
    {
        $meta = (array) $item->getAttribute('meta');
        // The monitor logs a task that runs in the background with none.
        $milliseconds = (int) round((float) ($meta['runtime'] ?? 0) * 1_000);
        $outcome = match ($item->getAttribute('type')) {
            MonitoredScheduledTaskLogItem::TYPE_FINISHED => RunOutcome::Succeeded,
            MonitoredScheduledTaskLogItem::TYPE_SKIPPED => RunOutcome::Skipped,
            default => RunOutcome::Failed,
        };

        return new self(
            $outcome,
            CarbonImmutable::instance($item->getAttribute('created_at'))->subMilliseconds($milliseconds),
            $milliseconds === 0 ? null : Took::of($milliseconds),
            isset($meta['exit_code']) ? (int) $meta['exit_code'] : null,
            $meta['failure_message'] ?? ($outcome === RunOutcome::Failed ? $reason : null),
        );
    }
}
