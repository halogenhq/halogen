<?php

declare(strict_types=1);

namespace App\Admin;

use Halogen\Action\Input;

final readonly class SubscriberExportOptions implements Input
{
    public function __construct(public bool $mask_addresses = false) {}
}
