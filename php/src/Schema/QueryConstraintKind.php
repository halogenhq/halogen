<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum QueryConstraintKind: string
{
    case Text = 'text';
    case Number = 'number';
    case Date = 'date';
    case Boolean = 'boolean';
    case Select = 'select';
    case Relationship = 'relationship';
}
