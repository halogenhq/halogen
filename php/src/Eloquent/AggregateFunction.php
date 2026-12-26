<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

/** @internal */
enum AggregateFunction: string
{
    case Count = 'count';
    case Exists = 'exists';
    case Sum = 'sum';
    case Avg = 'avg';
    case Max = 'max';
    case Min = 'min';
}
