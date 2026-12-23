<?php

declare(strict_types=1);

namespace Docs\Users\PasswordReset\Office;

// #region users-and-access/password-reset/request-check
use Halogen\Accounts\RequestPasswordReset;
use Halogen\Action\Input;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;

final class ForgotPassword extends RequestPasswordReset
{
    private const string OFFICE = '203.0.113.10';

    public function authenticate(Request $request, Input $data): void
    {
        if ($request->ip() !== self::OFFICE) {
            throw ValidationException::withMessages(['email' => 'Ask for a link from the office.']);
        }
    }
}
// #endregion users-and-access/password-reset/request-check
