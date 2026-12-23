<?php

declare(strict_types=1);

namespace Docs\Users\Login\Notice;

// #region users-and-access/login/customize-auth-pages-1
use Halogen\Accounts\Login;
use Halogen\Eloquent\Columns;
use Halogen\Form\Callout;
use Halogen\Form\Form;
use Halogen\Schema\Status;

final class TeamLogin extends Login
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            Callout::make('For the shop\'s team')->description('Ask an admin for an account.')->status(Status::Info),
            $this->email($columns),
            $this->password($columns),
            $this->remember($columns),
        ])->columns(1);
    }
}
// #endregion users-and-access/login/customize-auth-pages-1
