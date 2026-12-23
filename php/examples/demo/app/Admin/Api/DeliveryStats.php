<?php

declare(strict_types=1);

namespace App\Admin\Api;

/** What a script reads of an issue's delivery. */
final readonly class DeliveryStats
{
    public function __construct(public int $issue_id, public int $delivered, public int $opened, public int $bounced) {}
}
