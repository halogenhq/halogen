<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Http\Catalog;
use Halogen\Schema\Autocomplete;

/**
 * The page that a password reset's link opens. A class of your own takes its place with `passwordResetPages()`.
 *
 * @extends AccountPage<ResetPasswordData>
 */
class ResetPassword extends AccountPage
{
    protected string $data = ResetPasswordData::class;

    public function form(Columns $columns): Form
    {
        return Form::make([$this->email($columns), $this->password($columns), $this->passwordConfirmation($columns)])->columns(1);
    }

    /** @param Columns<ResetPasswordData> $columns */
    protected function email(Columns $columns): TextInput
    {
        return TextInput::make($columns->email)->label(Catalog::current()->message('auth.login.fields.email'))
            ->email()->required()->autocomplete(Autocomplete::Username)->readOnly();
    }

    /** @param Columns<ResetPasswordData> $columns */
    protected function password(Columns $columns): TextInput
    {
        return $this->passwordInput($columns->password, Catalog::current()->message('auth.password_reset.reset.fields.password'), Autocomplete::NewPassword)->autofocus();
    }

    /** @param Columns<ResetPasswordData> $columns */
    protected function passwordConfirmation(Columns $columns): TextInput
    {
        return $this->passwordInput($columns->password_confirmation, Catalog::current()->message('auth.password_reset.reset.fields.password_confirmation'), Autocomplete::NewPassword);
    }
}
