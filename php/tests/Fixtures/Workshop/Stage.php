<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

enum Stage: string
{
    case Waiting = 'waiting';
    case OnBench = 'on_bench';
    case Done = 'done';
}
