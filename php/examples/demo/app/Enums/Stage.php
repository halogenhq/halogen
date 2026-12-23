<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum Stage: string implements HasLabel
{
    use Labelled;

    case Pitch = 'pitch';
    case Draft = 'draft';
    case InReview = 'in_review';
    case Ready = 'ready';
}
