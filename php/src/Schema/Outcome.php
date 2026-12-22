<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum Outcome: string
{
    case Succeeded = 'succeeded';
    case Rejected = 'rejected';
    case Failed = 'failed';
    case NotAttempted = 'notAttempted';
}
