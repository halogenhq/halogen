<?php

declare(strict_types=1);

namespace Halogen\Transfers;

use Halogen\PanelDefinition;
use Illuminate\Cache\RateLimiter;
use Illuminate\Http\Exceptions\ThrottleRequestsException;
use Illuminate\Support\Facades\Auth;

/** @internal */
final readonly class TransferThrottle
{
    public function __construct(private RateLimiter $limiter, private PanelDefinition $panel) {}

    /** @param 'export'|'import' $transfer */
    public function attempt(string $transfer, int $perMinute): void
    {
        $key = "halogen-{$transfer}:{$this->panel->guard}:".hash('sha256', (string) Auth::id());
        if ($this->limiter->increment($key) > $perMinute) {
            throw new ThrottleRequestsException(headers: ['Retry-After' => max(1, $this->limiter->availableIn($key)), 'X-RateLimit-Limit' => $perMinute, 'X-RateLimit-Remaining' => 0]);
        }
    }
}
