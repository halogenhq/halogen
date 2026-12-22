<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ScreenPartKind: string
{
    case Table = 'table';
    case Stats = 'stats';
    case Chart = 'chart';
    case Record = 'record';
    case Widget = 'widget';
    case Text = 'text';
    case Notice = 'notice';
}
