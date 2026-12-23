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
     * @param  list<AiScope>  $scopes
     * @param  list<string>|null  $resources  Their slugs, or null for every resource.
     * @param  list<string>|null  $tenants  Their keys, or null for each that the user belongs to.
     */
    private function __construct(public array $scopes, public ?array $resources = null, public ?array $tenants = null) {}

    public static function make(AiScope $scope, AiScope ...$others): self
    {
        $scopes = [$scope, ...$others];

        return new self(array_values(array_filter(AiScope::cases(), fn (AiScope $one): bool => in_array($one, $scopes, true))));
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

        return new self($this->scopes, array_values(array_unique($resources)), $this->tenants);
    }

    /**
     * Keeps it to these tenants.
     *
     * @param  non-empty-list<Model>  $tenants
     */
    public function onlyTenants(array $tenants): self
    {
        return new self($this->scopes, $this->resources, array_map(self::tenantKey(...), $tenants));
    }

    /**
     * What a stored token holds, or null for anything that isn't Halogen's.
     *
     * @internal
     *
     * @param  array<mixed>  $abilities
     * @param  list<string>|null  $tenants
     */
    public static function parse(array $abilities, ?array $tenants): ?self
    {
        $scopes = $resources = [];
        foreach ($abilities as $ability) {
            $parts = is_string($ability) ? explode(':', $ability, 2) : [''];
            [$scope, $slug] = [AiScope::tryFrom($parts[0]), $parts[1] ?? null];
            if ($scope === null || $slug !== null && preg_match(self::SLUG, $slug) !== 1) {
                return null;
            }
            $scopes[$scope->value] = $scope;
            $resources[$scope->value][] = $slug;
        }
        if ($scopes === []) {
            return null;
        }
        // Each scope of a token holds the same resources.
        $held = array_values($resources)[0];
        $isWhole = in_array(null, $held, true);
        if (array_any($resources, fn (array $own): bool => $own !== $held) || $isWhole && $held !== [null]) {
            return null;
        }

        return new self(array_values($scopes), $isWhole ? null : array_values(array_filter($held, is_string(...))), $tenants);
    }

    /**
     * @internal
     *
     * @return list<string> As a token stores it, such as `read` or `read:posts`.
     */
    public function abilities(): array
    {
        return array_merge(...array_map(fn (AiScope $scope): array => $this->resources === null
            ? [$scope->value]
            : array_map(fn (string $slug): string => "{$scope->value}:{$slug}", $this->resources), $this->scopes));
    }

    /**
     * Whether it lets a program do so on the resource, or on none, which a grant of some resources doesn't.
     *
     * @internal
     */
    public function covers(AiScope $scope, ?string $slug): bool
    {
        return in_array($scope, $this->scopes, true) && ($this->resources === null || $slug !== null && in_array($slug, $this->resources, true));
    }

    /**
     * The scope to ask for, narrowed to the resource where the grant is.
     *
     * @internal
     */
    public function needed(AiScope $scope, ?string $slug): string
    {
        return $this->resources === null || $slug === null ? $scope->value : "{$scope->value}:{$slug}";
    }

    /** @internal */
    public function worksIn(?Model $tenant): bool
    {
        return $this->tenants === null || $tenant !== null && in_array(self::tenantKey($tenant), $this->tenants, true);
    }

    /** @internal */
    public static function tenantKey(Model $tenant): string
    {
        $key = $tenant->getKey();

        return is_scalar($key) ? (string) $key : throw new InvalidArgumentException('A tenant without a key is none that a grant can name.');
    }
}
