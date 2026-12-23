<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Models;

enum Status: string
{
    case Draft = 'draft';
    case InReview = 'in_review';
    case Published = 'published';
}
