<?php

declare(strict_types=1);

namespace Docs\Users\PasswordReset;

// #region users-and-access/password-reset/reset-page
use Halogen\Accounts\ResetPassword;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;

final class NewPassword extends ResetPassword
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            $this->email($columns),
            $this->password($columns)->helperText('Choose a strong password.'),
            $this->passwordConfirmation($columns),
        ])->columns(1);
    }
}
// #endregion users-and-access/password-reset/reset-page
