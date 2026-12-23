<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum SubscriberStatus: string implements HasLabel
{
    use Labelled;

    case Pending = 'pending';
    case Subscribed = 'subscribed';
    case Unsubscribed = 'unsubscribed';
    case Bounced = 'bounced';
}
