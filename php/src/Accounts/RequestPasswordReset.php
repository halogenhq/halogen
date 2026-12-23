<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Http\Catalog;
use Halogen\Schema\Autocomplete;

/**
 * The page that emails a link to reset a forgotten password. A class of your own takes its place with
 * `passwordResetPages()`.
 *
 * @extends AccountPage<PasswordResetRequest>
 */
class RequestPasswordReset extends AccountPage
{
    protected string $data = PasswordResetRequest::class;

    public function form(Columns $columns): Form
    {
        return Form::make([$this->email($columns)])->columns(1);
    }

    /** @param Columns<PasswordResetRequest> $columns */
    protected function email(Columns $columns): TextInput
    {
        return TextInput::make($columns->email)->label(Catalog::current()->message('auth.login.fields.email'))
            ->email()->required()->autocomplete(Autocomplete::Username)->autofocus();
    }
}
