<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Illuminate\Foundation\Auth\User;
use Spatie\Permission\Traits\HasRoles;

/** The user whom the plugin directory's check signs in, without a row. */
final class CheckUser extends User
{
    use HasRoles;

    protected $table = 'users';

    protected $attributes = ['id' => 1];
}
