<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;
use Illuminate\Bus\Batch as QueuedBatch;

/** How far a batch has come. */
enum BatchState: string implements HasColor, HasLabel
{
    case Running = 'running';
    case Finished = 'finished';
    /** A job failed for good, and a retry of it hasn't succeeded yet. */
    case Failing = 'failing';
    case Cancelled = 'cancelled';

    // A batch that allows failures goes on without the jobs that failed. Another is cancelled by its first.
    public static function of(QueuedBatch $batch): self
    {
        return match (true) {
            $batch->cancelled() => self::Cancelled,
            $batch->failedJobIds !== [] => self::Failing,
            $batch->finished() => self::Finished,
            default => self::Running,
        };
    }

    public function label(): string
    {
        return match ($this) {
            self::Running => __('Running'),
            self::Finished => __('Finished'),
            self::Failing => __('Failing'),
            self::Cancelled => __('Cancelled'),
        };
    }

    public function color(): Color
    {
        return match ($this) {
            self::Running => Color::Info,
            self::Finished => Color::Success,
            self::Failing => Color::Danger,
            self::Cancelled => Color::Gray,
        };
    }
}
