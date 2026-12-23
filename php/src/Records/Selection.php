<?php

declare(strict_types=1);

namespace Halogen\Records;

use Illuminate\Validation\ValidationException;

/**
 * The records that a program runs an action on: those that it names, or all that a list's query matches but some.
 *
 * @internal
 */
final readonly class Selection
{
    /**
     * @param  list<string>  $keys
     * @param  array<string, mixed>|null  $matching  What the list is asked, or null for the keys.
     * @param  list<string>  $except
     */
    public function __construct(public array $keys = [], public ?array $matching = null, public array $except = []) {}

    /** @throws ValidationException Under the part's name. */
    public static function of(mixed $sent): self
    {
        if ($sent === null) {
            return new self;
        }
        if (! is_array($sent) || $sent !== [] && array_is_list($sent)) {
            throw ValidationException::withMessages(['' => 'The selection is an object.']);
        }
        $refused = [];
        foreach ($sent as $name => $value) {
            $isTaken = match ($name) {
                'keys', 'except' => is_array($value) && array_is_list($value) && array_all($value, fn (mixed $key): bool => is_int($key) || is_string($key)),
                'all' => is_bool($value),
                'filters' => is_array($value) && ($value === [] || ! array_is_list($value)),
                'search', 'read' => is_string($value),
                default => null,
            };
            if ($isTaken !== true) {
                $refused[(string) $name] = match (true) {
                    $isTaken === null => "`{$name}` isn't part of a selection.",
                    $name === 'keys', $name === 'except' => 'It is a list of keys.',
                    default => "It isn't of the type that it takes.",
                };
            }
        }
        if ($refused !== []) {
            throw ValidationException::withMessages($refused);
        }
        /** @var array{keys?: list<int|string>, all?: bool, except?: list<int|string>, filters?: array<string, mixed>, search?: string, read?: string} $sent */
        $keys = self::texts($sent['keys'] ?? []);
        if ($sent['all'] ?? false) {
            if ($keys === []) {
                return new self(matching: ['filter' => $sent['filters'] ?? [], 'search' => $sent['search'] ?? null, 'read' => $sent['read'] ?? null], except: self::texts($sent['except'] ?? []));
            }
        } elseif (array_diff_key($sent, ['keys' => true, 'all' => true]) === []) {
            return new self($keys);
        }
        throw ValidationException::withMessages(['' => 'A selection is `keys`, or `all` with an optional `read`, `search`, `filters` and `except`.']);
    }

    /**
     * @param  list<int|string>  $keys
     * @return list<string>
     */
    private static function texts(array $keys): array
    {
        return array_values(array_unique(array_map(strval(...), $keys)));
    }
}
