<?php

declare(strict_types=1);

namespace Docs\Users\Registration\Rules;

// #region users-and-access/registration/4
use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\Registration;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Checkbox;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Schema\Autocomplete;
use Illuminate\Support\Str;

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
                ->helperText('Your work address, which receives the link to verify it.')
                ->dehydrateStateUsing(fn (string $email): string => Str::lower($email))
                ->endsWith('@example.com')
                ->uniqueIn((new Columns(User::class))->email),
            Checkbox::make($data->accepts_rules)->label('I\'ve read the team\'s rules for handling customers\' data')->accepted(),
        ])->columns(1);
    }

    public function register(Input $data, string $password): User
    {
        $user = (new User)->forceFill(['name' => $data->name, 'email' => $data->email, 'password' => $password, 'role' => Role::Staff]);
        $user->save();

        return $user;
    }
}
// #endregion users-and-access/registration/4
