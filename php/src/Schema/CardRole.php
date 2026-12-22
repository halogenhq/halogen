<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum CardRole: string
{
    case Title = 'title';
    case Description = 'description';
    case Badge = 'badge';
    case Meta = 'meta';
    case Image = 'image';
}
