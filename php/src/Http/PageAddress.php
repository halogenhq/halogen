<?php

declare(strict_types=1);

namespace Halogen\Http;

/**
 * The slug of a custom page, whose segments after the first may hold values, as `providers/{id}` does.
 *
 * @internal
 */
final readonly class PageAddress
{
    // What the panel's own routes call their parameters, in any of its languages.
    private const array TAKEN = ['action', 'field', 'grandparent', 'handler', 'key', 'owner', 'parent', 'record', 'related', 'relation', 'resource', 'tenant', 'token'];

    /** @var list<string> */
    private array $segments;

    public function __construct(public string $path)
    {
        $this->segments = explode('/', $path);
    }

    /** @return list<string> What the values are called, in their order. */
    public function names(): array
    {
        return array_map(fn (string $segment): string => substr($segment, 1, -1), array_values(array_filter($this->segments, self::isValue(...))));
    }

    /** @param array<string, string> $values */
    public function at(array $values): string
    {
        return implode('/', array_map(fn (string $segment): string => self::isValue($segment) ? rawurlencode($values[substr($segment, 1, -1)]) : $segment, $this->segments));
    }

    /** @return list<string> The paths before each value, from the top. */
    public function above(): array
    {
        return array_map(fn (int $at): string => implode('/', array_slice($this->segments, 0, $at)), array_keys(array_filter($this->segments, self::isValue(...))));
    }

    /** @return list<string> The paths that the address is under, from the top. */
    public function prefixes(): array
    {
        return array_map(fn (int $at): string => implode('/', array_slice($this->segments, 0, $at)), array_keys(array_slice($this->segments, 1, preserve_keys: true)));
    }

    /** @return list<bool> Sorts the fixed addresses first, and a fixed segment before a value in its place. */
    public function order(): array
    {
        return $this->names() === [] ? [] : array_map(self::isValue(...), $this->segments);
    }

    /** Whether one URL is at both, and neither has a fixed segment wherever the other has a value. */
    public function isAmbiguousWith(self $other): bool
    {
        if (count($this->segments) !== count($other->segments)) {
            return false;
        }
        $fixed = [];
        foreach ($this->segments as $at => $segment) {
            [$isValue, $isOther] = [self::isValue($segment), self::isValue($other->segments[$at])];
            if (! $isValue && ! $isOther && $segment !== $other->segments[$at]) {
                return false;
            }
            if ($isValue !== $isOther) {
                $fixed[(int) $isValue] = true;
            }
        }

        return count($fixed) !== 1;
    }

    /** What keeps the slug from being one, after the slug. */
    public function problem(): ?string
    {
        foreach ($this->segments as $segment) {
            $problem = match (true) {
                ! str_contains($segment, '{') => preg_match('/^[a-z0-9]+(?:-[a-z0-9]+)*$/D', $segment) === 1 ? null : "isn't in kebab case.",
                str_contains($segment, ':') => "reads a model's field in {$segment}. Name the value alone, and find the record in abilityRecord().",
                // Symfony takes no longer name.
                preg_match('/^\{[a-z][a-z0-9_]{0,31}\}$/D', $segment) !== 1 => "holds {$segment}, which is no value in snake case, such as {id}.",
                in_array(substr($segment, 1, -1), self::TAKEN, true) => "calls a value {$segment}, as the panel's own routes do. Give it another name.",
                default => null,
            };
            if ($problem !== null) {
                return $problem;
            }
        }
        $names = $this->names();

        return match (true) {
            self::isValue($this->segments[0]) => 'starts with a value, which every other page of the panel would match. Start it with a fixed segment, as in providers/{id}.',
            count(array_unique($names)) < count($names) => 'has two values of one name. Give each its own.',
            default => null,
        };
    }

    private static function isValue(string $segment): bool
    {
        return $segment !== '' && $segment[0] === '{';
    }
}
