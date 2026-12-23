<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Illuminate\Auth\Access\Response;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use WeakMap;

/**
 * What the gate and the billing provider answer. A page asks the same of a record for its row, its actions and its form, so a request that only
 * reads asks once. A write and a job ask each time, since what they change may change the answer.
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

    private ?bool $isSubscribed = null;

    public function __construct(private readonly Gate $gate)
    {
        $this->ofRecords = new WeakMap;
    }

    public function begin(bool $isRead): void
    {
        $this->kept = $isRead ? [] : null;
        $this->ofRecords = new WeakMap;
        $this->isSubscribed = null;
    }

    /**
     * What the billing provider says of the current tenant.
     *
     * @param  Closure(): bool  $ask
     */
    public function isSubscribed(Closure $ask): bool
    {
        return $this->kept === null ? $ask() : $this->isSubscribed ??= $ask();
    }

    /** @param Model|class-string|array{} $subject */
    public function inspect(string $ability, Model|string|array $subject = [], ?Authenticatable $user = null): Response
    {
        $ask = fn (): Response => ($user === null ? $this->gate : $this->gate->forUser($user))->inspect($ability, $subject);
        if ($this->kept === null) {
            return $ask();
        }
        $asked = $user ?? Auth::user();
        $id = $asked?->getAuthIdentifier();
        $key = $ability.' '.($asked === null ? '' : $asked::class).' '.(is_scalar($id) ? $id : '');
        if (! $subject instanceof Model) {
            return $this->kept["{$key} ".(is_string($subject) ? $subject : '')] ??= $ask();
        }
        $answers = $this->ofRecords[$subject] ?? [];
        $answers[$key] ??= $ask();
        $this->ofRecords[$subject] = $answers;

        return $answers[$key];
    }
}
