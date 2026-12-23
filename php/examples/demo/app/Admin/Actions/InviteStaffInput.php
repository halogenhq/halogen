<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use Halogen\Action\Input;

final readonly class InviteStaffInput implements Input
{
    /** @param list<array{name: string, email: string, role: string}> $staff */
    public function __construct(public array $staff) {}
}
