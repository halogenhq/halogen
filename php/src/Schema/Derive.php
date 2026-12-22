<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum Derive: string
{
    case Slug = 'slug';
    case Copy = 'copy';
    case Lowercase = 'lowercase';
    case Uppercase = 'uppercase';
    case Trim = 'trim';
}
