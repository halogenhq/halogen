<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Eloquent\Columns;
use Halogen\Form\Checkbox;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Http\Catalog;
use Halogen\Schema\Autocomplete;

/**
 * The page where a user logs in. A class of your own takes its place with `login()`.
 *
 * @extends AccountPage<LoginData>
 */
class Login extends AccountPage
{
    protected string $data = LoginData::class;

    public function form(Columns $columns): Form
    {
        return Form::make([$this->login($columns), $this->password($columns), $this->remember($columns)])->columns(1);
    }

    /** @param Columns<LoginData> $columns */
    protected function login(Columns $columns): TextInput
    {
        $field = self::loginField();
        $login = TextInput::make($columns->input($field))->required()->autocomplete(Autocomplete::Username)->autofocus();

        return $field === 'email' ? $login->label(Catalog::current()->message('auth.login.fields.email'))->email() : $login;
    }

    /** @param Columns<LoginData> $columns */
    protected function password(Columns $columns): TextInput
    {
        return $this->passwordInput($columns->password, Catalog::current()->message('auth.login.fields.password'), Autocomplete::CurrentPassword);
    }

    /** @param Columns<LoginData> $columns */
    protected function remember(Columns $columns): Checkbox
    {
        return Checkbox::make($columns->remember)->label(Catalog::current()->message('auth.login.fields.remember'));
    }
}
