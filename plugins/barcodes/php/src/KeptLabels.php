<?php

declare(strict_types=1);

namespace Halogen\Barcodes;

use Halogen\CurrentPanel;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Str;

/** @internal The labels between the action and the page, for an hour, for the user who chose them in the panel and the tenant. */
final readonly class KeptLabels
{
    public function __construct(private CurrentTenant $tenant) {}

    /** @param array<string, mixed> $labels */
    public function keep(array $labels): string
    {
        $token = Str::random(40);
        Cache::put($this->key($token), $labels, now()->addHour());

        return $token;
    }

    /** @return array<string, mixed>|null */
    public function find(string $token): ?array
    {
        $labels = Cache::get($this->key($token));

        return is_array($labels) ? $labels : null;
    }

    // The token of someone else, or of another tenant, names nothing.
    private function key(string $token): string
    {
        $user = Auth::user();

        return 'halogen.barcodes.'.hash('sha256', serialize([CurrentPanel::id(), $this->tenant->get()?->getKey(), $user === null ? null : $user::class, $user?->getAuthIdentifier(), $token]));
    }
}
