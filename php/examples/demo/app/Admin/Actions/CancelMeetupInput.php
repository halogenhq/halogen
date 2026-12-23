<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use Halogen\Action\Input;

final readonly class CancelMeetupInput implements Input
{
    public function __construct(public string $reason) {}
}
