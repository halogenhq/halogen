<?php

declare(strict_types=1);

namespace Docs\Users\Login\Network;

// #region users-and-access/login/customize-auth-pages-4
use Halogen\Accounts\Login;
use Halogen\Action\Input;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;

final class TeamLogin extends Login
{
    // The office's and the warehouse's addresses.
    private const array SHOP_NETWORK = ['203.0.113.10', '203.0.113.20'];

    public function authenticate(Request $request, Input $data): void
    {
        if (! in_array($request->ip(), self::SHOP_NETWORK, true)) {
            throw ValidationException::withMessages(['email' => 'Log in from the office or the warehouse.']);
        }
    }
}
// #endregion users-and-access/login/customize-auth-pages-4
