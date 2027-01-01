<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\HasLabel;

/** What a row of the finished jobs ran. */
enum RunKind: string implements HasLabel
{
    case Job = 'job';
    /** An action of a panel that runs on the queue. */
    case Action = 'action';
    case Task = 'task';

    public function label(): string
    {
        return match ($this) {
            self::Job => __('Job'),
            self::Action => __('Panel action'),
            self::Task => __('Task'),
        };
    }
}
