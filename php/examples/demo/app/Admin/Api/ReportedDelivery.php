<?php

declare(strict_types=1);

namespace App\Admin\Api;

use Halogen\Action\Input;

/** What the newsletter's provider reports of an issue, which fills its delivery. */
final readonly class ReportedDelivery implements Input
{
    public function __construct(public int $issue_id, public int $delivered, public int $opened, public int $bounced) {}
}
