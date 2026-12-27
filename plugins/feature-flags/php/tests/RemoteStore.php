<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags\Tests;

use Laravel\Pennant\Contracts\Driver;

/** A store of the application's own, which takes values and lists none. */
final class RemoteStore implements Driver
{
    /** @var array{feature: string|null, value: mixed} */
    public static array $last = ['feature' => null, 'value' => null];

    /** @var array<string, callable> */
    private array $defined = [];

    public function define(string $feature, callable $resolver): void
    {
        $this->defined[$feature] = $resolver;
    }

    /** @return array<string> */
    public function defined(): array
    {
        return array_keys($this->defined);
    }

    /**
     * @param  array<string, array<int, mixed>>  $features
     * @return array<string, array<int, mixed>>
     */
    public function getAll(array $features): array
    {
        return array_map(fn (array $scopes): array => array_map(fn (): bool => false, $scopes), $features);
    }

    public function get(string $feature, mixed $scope): mixed
    {
        return false;
    }

    public function set(string $feature, mixed $scope, mixed $value): void
    {
        self::$last = ['feature' => $feature, 'value' => $value];
    }

    public function setForAllScopes(string $feature, mixed $value): void
    {
        self::$last = ['feature' => $feature, 'value' => $value];
    }

    public function delete(string $feature, mixed $scope): void {}

    /** @param  array<string>|null  $features */
    public function purge(?array $features): void {}
}
