<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ActivityKind: string
{
    case Created = 'created';
    case Updated = 'updated';
    case Deleted = 'deleted';
    case Action = 'action';
    case BulkAction = 'bulkAction';
    case Security = 'security';
}
