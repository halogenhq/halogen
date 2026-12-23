<?php

declare(strict_types=1);

namespace App\Admin;

use Halogen\Action\Input;

final readonly class SubscriberImportOptions implements Input
{
    public function __construct(public bool $send_confirmation = false) {}
}
