<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Schema\AiScope;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;

/** What a token lets a program do, inside what its user may. */
final readonly class Grant
{
    private const string SLUG = '/^[a-z0-9]+(?:-[a-z0-9]+)*$/D';

    /**
     * @param  list<string>  $abilities  Such as `read` or `read:posts`, each once and none that a wider one covers.
     * @param  list<string>|null  $tenants  Their keys, or null for each that the user belongs to.
     */
    private function __construct(private array $abilities, public ?array $tenants = null) {}

    public static function make(AiScope $scope, AiScope ...$others): self
    {
        return self::of(array_map(fn (AiScope $one): string => $one->value, [$scope, ...array_values($others)]));
    }

    /**
     * Keeps it to the resources of these slugs.
     *
     * @param  non-empty-list<string>  $resources
     */
    public function only(array $resources): self
    {
        foreach ($resources as $slug) {
            if (preg_match(self::SLUG, $slug) !== 1) {
                throw new InvalidArgumentException("A grant can't name the resource [{$slug}].");
            }
        }

        return $this->within($resources);
    }

    /**
     * Keeps it to these tenants.
     *
     * @param  non-empty-list<Model>  $tenants
     */
    public function onlyTenants(array $tenants): self
    {
        return $this->inTenants(array_map(self::tenantKey(...), $tenants));
    }

    /**
     * What a stored token or a client's `scope` holds, or null for anything that isn't Halogen's.
     *
     * @internal
     *
     * @param  array<mixed>  $abilities
     * @param  list<string>|null  $tenants
     */
    public static function parse(array $abilities, ?array $tenants = null): ?self
    {
        $known = array_values(array_filter($abilities, function (mixed $ability): bool {
            $parts = is_string($ability) ? explode(':', $ability, 2) : [''];

            return AiScope::tryFrom($parts[0]) !== null && (! isset($parts[1]) || preg_match(self::SLUG, $parts[1]) === 1);
        }));

        return $known === [] || count($known) !== count($abilities) ? null : self::of(array_filter($known, is_string(...)), $tenants);
    }

    /**
     * @internal
     *
     * @return list<string> As a token stores it, such as `read` or `read:posts`.
     */
    public function abilities(): array
    {
        return $this->abilities;
    }

    /**
     * @internal
     *
     * @return list<AiScope>
     */
    public function scopes(): array
    {
        return array_values(array_filter(AiScope::cases(), fn (AiScope $scope): bool => array_any($this->abilities, fn (string $ability): bool => self::scopeOf($ability) === $scope->value)));
    }

    /**
     * @internal
     *
     * @return list<string>|null The slugs that it names, or null where a scope of it covers every resource.
     */
    public function resources(): ?array
    {
        $slugs = [];
        foreach ($this->abilities as $ability) {
            $slug = explode(':', $ability, 2)[1] ?? null;
            if ($slug === null) {
                return null;
            }
            $slugs[$slug] = $slug;
        }

        return array_values($slugs);
    }

    /** @internal */
    public function isEmpty(): bool
    {
        return $this->abilities === [] || $this->tenants === [];
    }

    /**
     * Whether it lets a program do so on the resource, or on none, which a grant of some resources doesn't.
     *
     * @internal
     */
    public function covers(AiScope $scope, ?string $slug): bool
    {
        return in_array($scope->value, $this->abilities, true) || $slug !== null && in_array("{$scope->value}:{$slug}", $this->abilities, true);
    }

    /**
     * The scope to ask for, narrowed to the resource where the grant is.
     *
     * @internal
     */
    public function needed(AiScope $scope, ?string $slug): string
    {
        return $slug === null || $this->resources() === null ? $scope->value : "{$scope->value}:{$slug}";
    }

    /** @internal */
    public function worksIn(?Model $tenant): bool
    {
        return $this->tenants === null || $tenant !== null && in_array(self::tenantKey($tenant), $this->tenants, true);
    }

    /**
     * Whether the other lets a program do all that this one does, wherever it does.
     *
     * @internal
     */
    public function isWithin(self $other): bool
    {
        return $this->beyond($other)->abilities === [];
    }

    /**
     * Whether the other works in every tenant where this one does.
     *
     * @internal
     */
    public function reachesNoFurther(self $other): bool
    {
        return $other->tenants === null || $this->tenants !== null && array_diff($this->tenants, $other->tenants) === [];
    }

    /**
     * What it lets a program do that the other doesn't.
     *
     * @internal
     */
    public function beyond(self $other): self
    {
        return $this->reachesNoFurther($other)
            ? new self(array_values(array_filter($this->abilities, fn (string $ability): bool => ! in_array($ability, $other->abilities, true) && ! in_array(self::scopeOf($ability), $other->abilities, true))), $this->tenants)
            : $this;
    }

    /**
     * With the other's scopes, in this one's tenants.
     *
     * @internal
     */
    public function with(self $other): self
    {
        return self::of([...$this->abilities, ...$other->abilities], $this->tenants);
    }

    /**
     * @internal
     *
     * @param  list<string>  $scopes
     */
    public function onlyScopes(array $scopes): self
    {
        return new self(array_values(array_filter($this->abilities, fn (string $ability): bool => in_array(self::scopeOf($ability), $scopes, true))), $this->tenants);
    }

    /**
     * @internal
     *
     * @param  list<string>  $slugs
     */
    public function within(array $slugs): self
    {
        $kept = [];
        foreach ($this->abilities as $ability) {
            foreach ($slugs as $slug) {
                if (! str_contains($ability, ':')) {
                    $kept[] = "{$ability}:{$slug}";
                } elseif (str_ends_with($ability, ":{$slug}")) {
                    $kept[] = $ability;
                }
            }
        }

        return self::of($kept, $this->tenants);
    }

    /**
     * @internal
     *
     * @param  list<string>|null  $keys
     */
    public function inTenants(?array $keys): self
    {
        return match (true) {
            $keys === null => $this,
            $this->tenants === null => new self($this->abilities, array_values(array_unique($keys))),
            default => new self($this->abilities, array_values(array_intersect($this->tenants, $keys))),
        };
    }

    /** @internal */
    public static function tenantKey(Model $tenant): string
    {
        $key = $tenant->getKey();

        return is_scalar($key) ? (string) $key : throw new InvalidArgumentException('A tenant without a key is none that a grant can name.');
    }

    /**
     * @param  array<string>  $abilities
     * @param  list<string>|null  $tenants
     */
    private static function of(array $abilities, ?array $tenants = null): self
    {
        $kept = [];
        foreach (AiScope::cases() as $scope) {
            $own = array_filter($abilities, fn (string $ability): bool => self::scopeOf($ability) === $scope->value);
            array_push($kept, ...in_array($scope->value, $own, true) ? [$scope->value] : array_values(array_unique($own)));
        }

        return new self($kept, $tenants);
    }

    private static function scopeOf(string $ability): string
    {
        return explode(':', $ability, 2)[0];
    }
}
