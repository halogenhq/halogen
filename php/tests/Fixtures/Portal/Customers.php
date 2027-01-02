<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Portal;

use Illuminate\Http\Request;
use Symfony\Component\HttpKernel\Exception\HttpException;

/** The application's guard. A customer's credential is in the session or in a header. */
final class Customers
{
    public static int $asked = 0;

    public static function user(Request $request): ?Customer
    {
        self::$asked++;
        if ($request->hasHeader('X-Revoked')) {
            $request->session()->forget('customer');
        }
        if ($request->hasHeader('X-Unreachable')) {
            throw new HttpException(502, "The identity provider doesn't answer.");
        }

        return Customer::query()->whereKey($request->header('X-Customer') ?? $request->session()->get('customer'))->first();
    }
}
