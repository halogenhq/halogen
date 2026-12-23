<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Accounts\Registration;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;

/** @extends Registration<SignUpData> */
final class SignUp extends Registration
{
    protected string $data = SignUpData::class;

    public function form(Columns $columns): Form
    {
        return Form::make([
            TextInput::make($columns->name)->required(),
            TextInput::make($columns->email)->email()->required()->uniqueIn((new Columns(Patron::class))->email),
            TextInput::make($columns->input('captcha')),
        ])->columns(1);
    }

    public function authenticate(Request $request, Input $data): void
    {
        if ($request->input('captcha') === 'robot') {
            throw ValidationException::withMessages(['captcha' => 'Are you a robot?']);
        }
    }

    public function register(Input $data, string $password): Authenticatable
    {
        return Patron::query()->create(['name' => $data->name, 'email' => $data->email, 'password' => $password]);
    }
}
