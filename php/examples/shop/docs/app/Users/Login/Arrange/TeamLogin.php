<?php

declare(strict_types=1);

namespace Docs\Users\Login\Arrange;

// #region users-and-access/login/customize-auth-pages-3
use Halogen\Accounts\Login;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Section;

final class TeamLogin extends Login
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            Section::make('Your account')->schema([
                $this->email($columns)->helperText('The address your invitation went to.'),
                $this->password($columns),
            ]),
            $this->remember($columns),
        ])->columns(1);
    }
}
// #endregion users-and-access/login/customize-auth-pages-3
