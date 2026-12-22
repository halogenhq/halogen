<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum RecordClick: string
{
    case Page = 'page';
    case Select = 'select';
    case Expand = 'expand';
    case Preview = 'preview';
}
