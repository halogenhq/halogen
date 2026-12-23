<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum IssueStatus: string implements HasLabel
{
    use Labelled;

    case Draft = 'draft';
    case Scheduled = 'scheduled';
    case Sent = 'sent';
}
