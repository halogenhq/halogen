<?php

declare(strict_types=1);

namespace Halogen\Tests\Contract;

use Illuminate\Pagination\CursorPaginator;
use Illuminate\Pagination\LengthAwarePaginator;
use Illuminate\Pagination\Paginator;

/** Values that a definition allows, written from its schema, so that each of its properties is met at least once. */
final class Samples
{
    // How deep a value goes before it keeps to what its schema requires. Each definition has samples of its own.
    private const int DEPTH = 1;

    private const array STRINGS = [
        '^[a-z0-9_]+(\.[a-z0-9_]+)*$' => 'layout.back',
        '^custom:[a-z0-9]+(-[a-z0-9]+)*$' => 'custom:forge-anvil',
        '^relationManager:.+$' => 'relationManager:comments',
        '^widget:.+$' => 'widget:views',
        '^[a-z0-9]+(-[a-z0-9]+)*$' => 'csv',
        '^([1-9][0-9]*d|mtd|qtd|ytd)$' => '30d',
        '^[a-z][a-z0-9_]*$' => 'total',
        '^(/([^~/]|~[01])*)+$' => '/title',
        '^halogen\.[^.]+(\.[^.]+)?\.[^.]+$' => 'halogen.admin.posts',
        '^halogen\.[^.]+(\.[^.]+)?\.[^.]+\.[^.]+$' => 'halogen.admin.posts.1',
        '^presence-halogen\.[^.]+(\.[^.]+)?\.[^.]+\.[^.]+$' => 'presence-halogen.admin.posts.1',
        '^halogen-user\.([^.]+\.)?[^.]+$' => 'halogen-user.1',
        '^halogen-navigation\.[^.]+(\.[^.]+)?$' => 'halogen-navigation.admin',
        '^halogen-collaboration\.[^.]+(\.[^.]+)?\.[^.]+\.[^.]+\.[^.]+$' => 'halogen-collaboration.admin.posts.1.body',
    ];

    /** @return list<mixed> */
    public static function of(string $definition): array
    {
        $branches = Definitions::branches(Definitions::at($definition));
        $count = max(1, count($branches));
        $samples = [self::write($definition, false, 0, 0)];
        for ($branch = 0; $branch < $count; $branch++) {
            $samples[] = self::write($definition, true, $branch, 0);
        }
        // The other schema of each union of two inside it, `null` most of all.
        $samples[] = self::write($definition, true, $count === 1 ? 1 : 0, 0, 1);

        return $samples;
    }

    /**
     * @param  int  $branch  Which of a union's schemas to take, where it has as many.
     * @param  int  $inner  The same for the unions inside it.
     */
    private static function write(string $place, bool $isFull, int $branch, int $depth, int $inner = 0): mixed
    {
        $node = Definitions::at($place);
        if ($depth > self::DEPTH) {
            [$isFull, $branch, $inner] = [false, 0, 0];
        }
        if (is_string($node['$ref'] ?? null)) {
            $target = Definitions::target($node['$ref']);

            return $target === 'Records' ? self::records($branch) : self::write($target, $isFull, $branch, $depth, $inner);
        }
        if ($place === 'Records') {
            return self::records($branch);
        }
        $tags = Definitions::unionTags($place);
        $branches = array_keys(Definitions::branches($node));
        if ($branches !== [] && ! isset($node['properties'])) {
            return self::write("{$place}/".$branches[min($branch, count($branches) - 1)], $isFull, $inner, $depth, $inner);
        }
        if (isset($node['allOf'])) {
            $parts = $tags;
            foreach (array_keys((array) $node['allOf']) as $index) {
                $parts += (array) self::write("{$place}/allOf/{$index}", $isFull, $branch, $depth, $inner);
            }

            return (object) $parts;
        }
        if (array_key_exists('const', $node)) {
            return $node['const'];
        }
        if (isset($node['enum'])) {
            return ((array) $node['enum'])[0];
        }
        $types = (array) ($node['type'] ?? match (true) {
            isset($node['properties']) => 'object',
            isset($node['pattern']) => 'string',
            default => 'unknown',
        });

        return match ($types[min($branch, count($types) - 1)]) {
            'string' => self::string($node),
            'integer' => max(1, self::integer($node['minimum'] ?? 1)),
            'number' => 1.5,
            'boolean' => true,
            'null' => null,
            'array' => self::items($place, $node, $isFull, $depth, $inner),
            'object' => (object) ($tags + (array) self::properties($place, $node, $isFull, $depth, $inner)),
            default => (object) ['open' => (object) [], 'list' => []],
        };
    }

    /**
     * @param  array<string, mixed>  $node
     * @return list<mixed>
     */
    private static function items(string $place, array $node, bool $isFull, int $depth, int $inner): array
    {
        if (isset($node['prefixItems'])) {
            return array_map(
                fn (int $index): mixed => self::write("{$place}/prefixItems/{$index}", $isFull, $inner, $depth + 1, $inner),
                array_keys(array_values((array) $node['prefixItems'])),
            );
        }
        $count = max($isFull ? 1 : 0, self::integer($node['minItems'] ?? 0));

        return array_fill(0, $count, is_array($node['items'] ?? null) ? self::write("{$place}/items", $isFull, $inner, $depth + 1, $inner) : 'draft');
    }

    /** @param array<string, mixed> $node */
    private static function properties(string $place, array $node, bool $isFull, int $depth, int $inner): object
    {
        $object = [];
        foreach ((array) ($node['properties'] ?? []) as $name => $property) {
            if ($property !== false && ($isFull || in_array($name, (array) ($node['required'] ?? []), true))) {
                $object[$name] = self::write("{$place}/properties/{$name}", $isFull, $inner, $depth + 1, $inner);
            }
        }
        foreach (array_keys((array) ($node['patternProperties'] ?? [])) as $pattern) {
            if ($isFull) {
                $object[self::STRINGS[$pattern]] = self::write("{$place}/patternProperties/{$pattern}", $isFull, $inner, $depth + 1, $inner);
            }
        }
        // A `not` that requires two properties lets a value have either.
        $not = (array) ($node['not'] ?? []);
        /** @var list<string> $either */
        $either = $not['required'] ?? [];
        if ($isFull && $either !== []) {
            unset($object[$either[$inner]]);
        }
        $names = $node['propertyNames'] ?? null;
        $isOpen = ($node['additionalProperties'] ?? false) !== false && ! isset($node['properties']);
        if ($isFull && $isOpen) {
            // A numeric key is one that PHP turns into an integer.
            $key = is_array($names) ? self::write("{$place}/propertyNames", $isFull, 0, $depth) : '12';
            assert(is_string($key));
            $object[$key] = self::write("{$place}/additionalProperties", $isFull, $inner, $depth + 1, $inner);
        } elseif ($isFull && ($node['additionalProperties'] ?? null) === true) {
            $object['zoom'] = 13;
        }

        return (object) $object;
    }

    /** @param array<string, mixed> $node */
    private static function string(array $node): string
    {
        if (isset($node['pattern'])) {
            assert(is_string($node['pattern']));

            return self::STRINGS[$node['pattern']];
        }

        return match (true) {
            ($node['format'] ?? null) === 'date' => '2026-12-01',
            ($node['format'] ?? null) === 'date-time' => '2026-12-01T00:00:00Z',
            ($node['format'] ?? null) === 'uri' => 'https://halogen.test/run',
            ($node['maxLength'] ?? null) === 1 => ',',
            default => 'text',
        };
    }

    private static function integer(mixed $value): int
    {
        assert(is_int($value));

        return $value;
    }

    private static function records(int $kind): mixed
    {
        $records = [['id' => 1, 'title' => 'Rust'], ['id' => 2, 'title' => 'Go']];

        return json_decode((string) json_encode(match ($kind) {
            0 => new LengthAwarePaginator($records, 30, 2, 2, ['path' => '/admin/posts']),
            1 => new Paginator($records, 2, 2, ['path' => '/admin/posts']),
            default => new CursorPaginator($records, 2, null, ['path' => '/admin/posts', 'parameters' => ['id']]),
        }));
    }
}
