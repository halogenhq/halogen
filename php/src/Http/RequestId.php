<?php

declare(strict_types=1);

namespace Halogen\Http;

use Illuminate\Http\Request;
use Illuminate\Support\Facades\Context;

/** @internal */
final class RequestId
{
    public const string HEADER = 'X-Request-Id';

    // Laravel's context puts it on each line of the log, and on those of the jobs that the request dispatches.
    private const string CONTEXT = 'request_id';

    // Keeps the ID that a load balancer gave the request, unless it could forge a line of the log.
    public static function begin(Request $request): string
    {
        $given = (string) $request->headers->get(self::HEADER);
        $id = preg_match('/\A[A-Za-z0-9_.:-]{1,128}\z/', $given) === 1 ? $given : bin2hex(random_bytes(16));
        Context::add(self::CONTEXT, $id);

        return $id;
    }

    public static function current(): string
    {
        $id = Context::get(self::CONTEXT);

        return is_string($id) ? $id : '';
    }
}
