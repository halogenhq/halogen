<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum RecordActionsPosition: string
{
    case AfterColumns = 'afterColumns';
    case BeforeColumns = 'beforeColumns';
    case BeforeCells = 'beforeCells';
}
