<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum CommentStatus: string implements HasLabel
{
    use Labelled;

    case Pending = 'pending';
    case Approved = 'approved';
    case Spam = 'spam';
}
