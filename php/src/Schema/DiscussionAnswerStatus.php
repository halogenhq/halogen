<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
enum DiscussionAnswerStatus: string
{
    case Running = 'running';
    case Completed = 'completed';
    case Failed = 'failed';
}
