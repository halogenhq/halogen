<?php

declare(strict_types=1);

namespace Docs\Users\Login\Acknowledge;

// #region users-and-access/login/customize-auth-pages-5
use Halogen\Accounts\Login;
use Halogen\Eloquent\Columns;
use Halogen\Form\Checkbox;
use Halogen\Form\Form;

final class TeamLogin extends Login
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            $this->login($columns),
            $this->password($columns),
            $this->remember($columns),
            Checkbox::make($columns->input('acknowledges_team_account'))->label('I am using my own team account')->accepted(),
        ])->columns(1);
    }
}
// #endregion users-and-access/login/customize-auth-pages-5
