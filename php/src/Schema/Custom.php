<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum Custom: string
{
    case Field = 'field';
    case Entry = 'entry';
    case Column = 'column';
    case Filter = 'filter';
    case Layout = 'layout';
}
