<?php

declare(strict_types=1);

namespace App\Write;

use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\Registration;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Callout;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\Status;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;

/**
 * Where a freelance writer signs up, of no publication until an editor adds them to one.
 *
 * @extends Registration<SignUpData>
 */
final class SignUp extends Registration
{
    protected string $data = SignUpData::class;

    public function form(Columns $writer): Form
    {
        return Form::make([
            Callout::make(__('Write for us'))
                ->description(__('Once you verify your email address, an editor adds you to the publications you write for.'))
                ->status(Status::Info),
            TextInput::make($writer->name)
                ->label('Họ và tên')
                ->required()
                ->maxLength(255)
                ->autocomplete(Autocomplete::Name)
                ->autofocus()
                ->helperText(__('Printed under your articles.')),
            TextInput::make($writer->email)->label('Địa chỉ email')->email()->required()->maxLength(255)->autocomplete(Autocomplete::Username),
        ])->columns(1);
    }

    public function register(Input $data, string $password): User
    {
        // An address opens one account, whatever its case.
        $email = Str::lower($data->email);
        if (User::query()->where('email', $email)->exists()) {
            throw ValidationException::withMessages(['email' => __('The email has already been taken.')]);
        }
        $user = (new User)->forceFill(['name' => $data->name, 'email' => $email, 'password' => $password, 'role' => Role::Contributor, 'locale' => 'vi']);
        $user->save();

        return $user;
    }
}
