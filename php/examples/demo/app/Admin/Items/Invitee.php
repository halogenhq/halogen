<?php

declare(strict_types=1);

namespace App\Admin\Items;

use App\Enums\Role;
use Halogen\Action\Input;

final readonly class Invitee implements Input
{
    public function __construct(public string $name, public string $email, public Role $role) {}
}
