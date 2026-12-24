<?php

declare(strict_types=1);

namespace Halogen\Table;

/** Where a sort puts the records without a value, in both directions. */
enum Nulls
{
    case First;
    case Last;
}
