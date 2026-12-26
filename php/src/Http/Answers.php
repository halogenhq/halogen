<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Authorization\AbilityNames;
use Halogen\PanelDefinition;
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

    /** @var array<string, bool|null> What the panel's `authorizeUsing()` said of each ability. */
    private array $granted = [];

    /** @var array<string, bool> By tenant. */
    private array $areSubscribed = [];

    /** @param bool $isHooked Whether the panel's `authorizeUsing()` answers before the gate. */
    public function __construct(private readonly Gate $gate, private readonly CurrentTenant $tenant, private readonly AbilityNames $names, private readonly bool $isHooked = true)
    {
        $this->ofRecords = new WeakMap;
    }

    public function begin(bool $isRead): void
    {
        $this->kept = $isRead ? [] : null;
        $this->ofRecords = new WeakMap;
        $this->areSubscribed = [];
        $this->granted = [];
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

    /**
     * @param  Model|class-string|array{}  $subject
     * @param  PanelDefinition|null  $panel  Whose `authorizeUsing()` answers first, where it isn't the panel that runs.
     */
    public function inspect(string $ability, Model|string|array $subject = [], ?Authenticatable $user = null, ?PanelDefinition $panel = null): Response
    {
        return $this->answer($ability, $subject, $user, $panel ?? ($this->isHooked && app()->bound(PanelDefinition::class) ? app(PanelDefinition::class) : null));
    }

    /**
     * Whether the user has an ability that takes something from them, such as a table's `readOnlyFor()`. The panel's
     * `authorizeUsing()` grants, so it has no say.
     *
     * @param  Model|class-string|array{}  $subject
     */
    public function restricts(string $ability, Model|string|array $subject = []): bool
    {
        return $this->answer($ability, $subject, null, null)->allowed();
    }

    /**
     * What a panel's `authorizeUsing()` says before the gate.
     *
     * @param  Model|class-string|array{}  $subject
     */
    private function before(PanelDefinition $panel, Authenticatable $user, string $ability, Model|string|array $subject = []): ?bool
    {
        $named = $panel->extensions->authorizers === [] ? null : $this->names->of($ability, $subject);
        // The gate denies what nothing answers, whatever a role holds.
        if ($named === null) {
            return null;
        }
        $key = $this->keyOf("{$panel->id} {$named->name}", $user);
        if ($this->kept !== null && array_key_exists($key, $this->granted)) {
            return $this->granted[$key];
        }
        $granted = null;
        foreach ($panel->extensions->authorizers as $authorize) {
            $granted ??= $authorize($user, $named);
        }

        return $this->granted[$key] = $granted;
    }

    /** @param Model|class-string|array{} $subject */
    private function answer(string $ability, Model|string|array $subject, ?Authenticatable $user, ?PanelDefinition $panel): Response
    {
        $asked = $user ?? Auth::user();
        $ask = function () use ($ability, $subject, $user, $asked, $panel): Response {
            $granted = $panel !== null && $asked !== null ? $this->before($panel, $asked, $ability, $subject) : null;

            return match ($granted) {
                true => Response::allow(),
                false => Response::deny(),
                null => ($user === null ? $this->gate : $this->gate->forUser($user))->inspect($ability, $subject),
            };
        };
        if ($this->kept === null) {
            return $ask();
        }
        $key = $this->keyOf($panel === null ? $ability : "{$panel->id} {$ability}", $asked);
        if (! $subject instanceof Model) {
            return $this->kept["{$key} ".(is_string($subject) ? $subject : '')] ??= $ask();
        }
        $answers = $this->ofRecords[$subject] ?? [];
        $answers[$key] ??= $ask();
        $this->ofRecords[$subject] = $answers;

        return $answers[$key];
    }

    private function keyOf(string $ability, ?Authenticatable $user): string
    {
        return (string) json_encode([$ability, $user === null ? null : [$user::class, $user->getAuthIdentifier()], $this->tenantKey()], JSON_THROW_ON_ERROR);
    }

    /** @return array{class-string, mixed}|null */
    private function tenantKey(): ?array
    {
        $tenant = $this->tenant->get();

        return $tenant === null ? null : [$tenant::class, $tenant->getKey()];
    }
}
