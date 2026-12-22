<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Admin;

use Illuminate\Http\Request;
use Inertia\Middleware;

// The host's, as its `web` group carries it.
final class HandleInertiaRequests extends Middleware
{
    public function version(Request $request): string
    {
        return 'the-hosts-version';
    }

    /** @return array<string, mixed> */
    public function share(Request $request): array
    {
        return [...parent::share($request), 'host' => true];
    }
}
