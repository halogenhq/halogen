<?php

declare(strict_types=1);

namespace Docs\Users\Login\Lowercase;

// #region users-and-access/login/lowercase
use Halogen\Accounts\Login;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Illuminate\Support\Str;

final class TeamLogin extends Login
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            $this->login($columns)->dehydrateStateUsing(fn (string $email): string => Str::lower($email)),
            $this->password($columns),
            $this->remember($columns),
        ])->columns(1);
    }
}
// #endregion users-and-access/login/lowercase
