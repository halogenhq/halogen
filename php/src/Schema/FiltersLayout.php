<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum FiltersLayout: string
{
    case Dropdown = 'dropdown';
    case Modal = 'modal';
    case AboveContent = 'aboveContent';
    case AboveContentCollapsible = 'aboveContentCollapsible';
    case BelowContent = 'belowContent';
    case BeforeContent = 'beforeContent';
    case AfterContent = 'afterContent';
    case BeforeContentCollapsible = 'beforeContentCollapsible';
    case AfterContentCollapsible = 'afterContentCollapsible';
}
