<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum BuiltinFilterName: string
{
    case TernaryFilter = 'TernaryFilter';
    case TrashedFilter = 'TrashedFilter';
    case SelectFilter = 'SelectFilter';
    case QueryFilter = 'QueryFilter';
    case QueryBuilder = 'QueryBuilder';
    case DateFilter = 'DateFilter';
}
