<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

enum OrderStatus: string
{
    case Open = 'open';
    case Sent = 'sent';
}
