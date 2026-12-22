<?php

declare(strict_types=1);

namespace Halogen\Tests\Contract;

use Generator;

// Where a document holds a value of a definition that has a PHP type, found by walking the document and its schema.
final class Occurrences
{
    /** @var array<string, object> */
    private static array $schemas = [];

    /** @var array<string, bool> The answers for the values met so far, most of which recur. */
    private static array $valid = [];

    /** @return Generator<int, array{string, mixed}> */
    public static function in(string $schema, mixed $value): Generator
    {
        [$file, $pointer] = explode('#', $schema);
        $definition = basename($file).'#'.$pointer;
        if (str_starts_with($file, 'contract/') && Wire::typeOf($definition) !== null && self::isValid($schema, $value)) {
            yield [$definition, $value];
        }
        yield from self::visit(self::resolve($file, $pointer), $file, $value);
    }

    /** @return Generator<int, array{string, mixed}> */
    private static function visit(mixed $schema, string $file, mixed $value): Generator
    {
        if (! is_object($schema)) {
            return;
        }
        $schema = get_object_vars($schema);
        $ref = $schema['$ref'] ?? null;
        if (is_string($ref)) {
            [$path, $pointer] = explode('#', $ref);
            $target = $path === '' ? $file : self::normalize(dirname($file).'/'.$path);
            yield from self::in("{$target}#{$pointer}", $value);
        }
        foreach (['allOf', 'anyOf', 'oneOf'] as $keyword) {
            foreach ((array) ($schema[$keyword] ?? []) as $branch) {
                yield from self::visit($branch, $file, $value);
            }
        }
        if (is_array($value)) {
            foreach ($value as $item) {
                yield from self::visit($schema['items'] ?? null, $file, $item);
            }
        }
        if (is_object($value)) {
            $properties = (array) ($schema['properties'] ?? []);
            foreach (get_object_vars($value) as $name => $property) {
                yield from self::visit($properties[$name] ?? $schema['additionalProperties'] ?? null, $file, $property);
            }
        }
    }

    private static function isValid(string $schema, mixed $value): bool
    {
        return self::$valid[$schema.' '.json_encode($value)] ??= Contract::problems($schema, $value) === [];
    }

    private static function resolve(string $file, string $pointer): mixed
    {
        $node = self::$schemas[$file] ??= self::read($file);
        foreach (array_filter(explode('/', $pointer)) as $key) {
            $node = is_object($node) ? $node->{$key} ?? null : null;
        }

        return $node;
    }

    private static function read(string $file): object
    {
        $schema = json_decode((string) file_get_contents(Contract::root().'/'.$file), flags: JSON_THROW_ON_ERROR);
        assert(is_object($schema));

        return $schema;
    }

    private static function normalize(string $path): string
    {
        $parts = [];
        foreach (explode('/', $path) as $part) {
            if ($part === '..') {
                array_pop($parts);
            } elseif ($part !== '.') {
                $parts[] = $part;
            }
        }

        return implode('/', $parts);
    }
}
