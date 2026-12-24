<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Schema\MessageStatus;

/**
 * @internal
 */
enum AnswerStatus: string
{
    case Running = 'running';
    case AwaitingApproval = 'awaiting_approval';
    case Completed = 'completed';
    case Stopped = 'stopped';
    case Failed = 'failed';
    case Interrupted = 'interrupted';

    /** Whether its conversation takes no message meanwhile, or only one that answers it. */
    public function isOpen(): bool
    {
        return $this === self::Running || $this === self::AwaitingApproval;
    }

    public function toSchema(): MessageStatus
    {
        return match ($this) {
            self::Running => MessageStatus::Running,
            self::AwaitingApproval => MessageStatus::AwaitingApproval,
            self::Completed => MessageStatus::Completed,
            self::Stopped => MessageStatus::Stopped,
            self::Failed => MessageStatus::Failed,
            self::Interrupted => MessageStatus::Interrupted,
        };
    }
}
