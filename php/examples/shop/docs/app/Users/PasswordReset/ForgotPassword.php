<?php

declare(strict_types=1);

namespace Docs\Users\PasswordReset;

// #region users-and-access/password-reset/request-page
use Halogen\Accounts\RequestPasswordReset;
use Halogen\Eloquent\Columns;
use Halogen\Form\Callout;
use Halogen\Form\Form;
use Halogen\Schema\Status;

final class ForgotPassword extends RequestPasswordReset
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            Callout::make('Use your work address')->description('The link goes to the address you log in with.')->status(Status::Info),
            $this->email($columns),
        ])->columns(1);
    }
}
// #endregion users-and-access/password-reset/request-page
