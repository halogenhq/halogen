<?php

declare(strict_types=1);

namespace Halogen\Authorization;

use Closure;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use ReflectionFunction;
use ReflectionMethod;

/**
 * What answers an ability, found as Laravel's gate finds it: the model's policy, then the gate's own.
 *
 * @internal
 */
final readonly class AbilityNames
{
    private const string GATE = 'Gate';

    public function __construct(private Gate $gate) {}

    /**
     * Null for one that nothing answers, which the gate denies.
     *
     * @param  Model|class-string|array{}  $subject
     */
    public function of(string $ability, Model|string|array $subject): ?PolicyAbility
    {
        $method = $this->method($ability, $subject);
        if ($method !== null) {
            return new PolicyAbility(class_basename($method[0]), Str::snake($method[1]), self::takesRecord(method_exists(...$method) ? new ReflectionMethod(...$method) : null));
        }
        $own = $this->gate->abilities()[$ability] ?? null;

        return $own === null ? null : new PolicyAbility(self::GATE, self::snake($ability), self::takesRecord($own instanceof Closure ? new ReflectionFunction($own) : null));
    }

    /** @param class-string<Model> $model */
    public function isInPolicy(string $ability, string $model): bool
    {
        return $this->method($ability, $model) !== null;
    }

    /**
     * Whether the policy's method answers for a guest, as Laravel's gate reads it from the type of the user.
     *
     * @param  class-string<Model>  $model
     */
    public function takesGuest(string $ability, string $model): bool
    {
        $method = $this->method($ability, $model);
        $user = $method !== null && method_exists(...$method) ? (new ReflectionMethod(...$method))->getParameters()[0] ?? null : null;

        return $user !== null && ($user->hasType() && $user->allowsNull() || $user->isDefaultValueAvailable() && $user->getDefaultValue() === null);
    }

    /**
     * What decides it, which two abilities of one name may differ in.
     *
     * @param  class-string|array{}  $subject
     */
    public function decider(string $ability, string|array $subject): string
    {
        $method = $this->method($ability, $subject);

        return $method === null ? $ability : $method[0]::class."::{$method[1]}()";
    }

    /**
     * The policy's method to check once it has refused, such as `PostPolicy::viewAny()`. Null for a policy without it.
     *
     * @param  class-string<Model>  $model
     */
    public function policyMethod(string $ability, string $model): ?string
    {
        return $this->isInPolicy($ability, $model) ? Str::afterLast($this->decider($ability, $model), '\\') : null;
    }

    /**
     * @param  Model|class-string|array{}  $subject
     * @return array{object, string}|null
     */
    private function method(string $ability, Model|string|array $subject): ?array
    {
        $policy = $subject === [] ? null : $this->gate->getPolicyFor($subject);
        $method = str_contains($ability, '-') ? Str::camel($ability) : $ability;

        return is_object($policy) && is_callable([$policy, $method]) ? [$policy, $method] : null;
    }

    private static function takesRecord(ReflectionMethod|ReflectionFunction|null $answer): bool
    {
        return $answer !== null && $answer->getNumberOfRequiredParameters() > 1;
    }

    /** `Gate::define()` takes any string, such as `reports.view` or `viewReports`. */
    private static function snake(string $ability): string
    {
        return trim((string) preg_replace('/[^a-z0-9]+/', '_', Str::snake($ability)), '_');
    }
}
