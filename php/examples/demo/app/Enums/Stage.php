<?php

declare(strict_types=1);

namespace App\Enums;

enum Stage: string
{
    case Pitch = 'pitch';
    case Draft = 'draft';
    case InReview = 'in_review';
    case Ready = 'ready';
}
