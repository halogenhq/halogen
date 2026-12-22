<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum MessageStatus: string
{
    case Running = 'running';
    case AwaitingApproval = 'awaitingApproval';
    case Completed = 'completed';
    case Stopped = 'stopped';
    case Failed = 'failed';
    case Interrupted = 'interrupted';
}
