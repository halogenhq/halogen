<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Auth\Access\Response;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use WeakMap;

/**
 * What the gate and the billing provider answer. A page asks the same of a record for its row, its actions and its form, so
 * a request that only reads asks the gate once, for each user and each tenant. A write and a job ask it each time, since what
 * they change may change the answer. The provider answers once for each tenant.
 *
 * @internal
 */
#[Scoped]
final class Answers
{
    /** @var array<string, Response>|null Null where each question is asked again. */
    private ?array $kept = null;

    /** @var WeakMap<Model, array<string, Response>> */
    private WeakMap $ofRecords;

    /** @var array<string, bool> By tenant. */
    private array $areSubscribed = [];

    public function __construct(private readonly Gate $gate, private readonly CurrentTenant $tenant)
    {
        $this->ofRecords = new WeakMap;
    }

    public function begin(bool $isRead): void
    {
        $this->kept = $isRead ? [] : null;
        $this->ofRecords = new WeakMap;
        $this->areSubscribed = [];
    }

    /**
     * What the billing provider says of the current tenant.
     *
     * @param  Closure(): bool  $ask
     */
    public function isSubscribed(Closure $ask): bool
    {
        return $this->areSubscribed[(string) json_encode($this->tenantKey(), JSON_THROW_ON_ERROR)] ??= $ask();
    }

    /** @param Model|class-string|array{} $subject */
    public function inspect(string $ability, Model|string|array $subject = [], ?Authenticatable $user = null): Response
    {
        $ask = fn (): Response => ($user === null ? $this->gate : $this->gate->forUser($user))->inspect($ability, $subject);
        if ($this->kept === null) {
            return $ask();
        }
        $asked = $user ?? Auth::user();
        $key = (string) json_encode([$ability, $asked === null ? null : [$asked::class, $asked->getAuthIdentifier()], $this->tenantKey()], JSON_THROW_ON_ERROR);
        if (! $subject instanceof Model) {
            return $this->kept["{$key} ".(is_string($subject) ? $subject : '')] ??= $ask();
        }
        $answers = $this->ofRecords[$subject] ?? [];
        $answers[$key] ??= $ask();
        $this->ofRecords[$subject] = $answers;

        return $answers[$key];
    }

    /** @return array{class-string, mixed}|null */
    private function tenantKey(): ?array
    {
        $tenant = $this->tenant->get();

        return $tenant === null ? null : [$tenant::class, $tenant->getKey()];
    }
}
