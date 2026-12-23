<?php

declare(strict_types=1);

namespace App\Enums;

enum IssueStatus: string
{
    case Draft = 'draft';
    case Scheduled = 'scheduled';
    case Sent = 'sent';
}
