<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Illuminate\Contracts\Auth\Authenticatable;

/**
 * Where a panel answers, what runs around its requests and how it words those that fail.
 *
 * @internal
 */
final class Serving
{
    public ?string $domain = null;

    /** @var list<string> */
    public array $middleware = [];

    /** @var list<string> */
    public array $authMiddleware = [];

    /** @var string|(Closure(Authenticatable): ?string)|null */
    public string|Closure|null $homeUrl = null;

    /** @var array<int, array{string, string|null}> The title and the body of each status. */
    public array $errors = [];

    public bool $hasErrorNotifications = true;
}
