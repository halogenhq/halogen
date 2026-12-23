<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\Role;
use Halogen\Action\Input;

final readonly class ChangeRoleInput implements Input
{
    public function __construct(public Role $role) {}
}
