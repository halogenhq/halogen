<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ActionView: string
{
    case Button = 'button';
    case Link = 'link';
    case IconButton = 'iconButton';
    case Badge = 'badge';
}
