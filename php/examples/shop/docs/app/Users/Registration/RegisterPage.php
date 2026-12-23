<?php

declare(strict_types=1);

namespace Docs\Users\Registration;

// #region users-and-access/registration/2
use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\Registration;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Schema\Autocomplete;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;

/** @extends Registration<RegisterData> */
final class RegisterPage extends Registration
{
    protected string $data = RegisterData::class;

    public function form(Columns $data): Form
    {
        return Form::make([
            TextInput::make($data->name)->required()->maxLength(255)->autocomplete(Autocomplete::Name)->autofocus(),
            TextInput::make($data->email)
                ->label('Email address')
                ->email()
                ->required()
                ->maxLength(255)
                ->autocomplete(Autocomplete::Username)
                ->dehydrateStateUsing(fn (string $email): string => Str::lower($email))
                ->uniqueIn((new Columns(User::class))->email),
        ])->columns(1);
    }

    public function register(Input $data, string $password): User
    {
        if (! Str::endsWith($data->email, '@example.com')) {
            throw ValidationException::withMessages(['email' => 'Sign up with your work address.']);
        }
        $user = (new User)->forceFill(['name' => $data->name, 'email' => $data->email, 'password' => $password, 'role' => Role::Staff]);
        $user->save();

        return $user;
    }
}
// #endregion users-and-access/registration/2
