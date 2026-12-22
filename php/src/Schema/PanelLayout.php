<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum PanelLayout: string
{
    case List = 'list';
    case Grid = 'grid';
}
