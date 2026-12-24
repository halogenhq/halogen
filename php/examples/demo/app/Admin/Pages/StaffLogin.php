<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use Halogen\Accounts\Login;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;

/** The panel's login page, whose visitors on the public demo only press "Log in". */
final class StaffLogin extends Login
{
    protected function login(Columns $columns): TextInput
    {
        return self::startsWith(parent::login($columns), config('services.demo.login_email'));
    }

    protected function password(Columns $columns): TextInput
    {
        return self::startsWith(parent::password($columns), config('services.demo.login_password'));
    }

    private static function startsWith(TextInput $field, mixed $value): TextInput
    {
        return is_string($value) ? $field->default($value) : $field;
    }
}
