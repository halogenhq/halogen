<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Illuminate\Support\Str;

/**
 * Something of the panel that the user's message shares, by reference. The server reads it again as the user.
 *
 * @internal
 */
final readonly class SharedItem
{
    private const array PARTS = [
        'record' => ['resource', 'key', 'parent'],
        'list' => ['resource', 'query', 'parent'],
        'selection' => ['resource', 'selection', 'query', 'parent'],
        'form' => ['resource', 'values', 'key', 'parent'],
        'screen' => ['id'],
    ];

    private const int LONGEST_QUERY = 8192;

    private const int BYTES = 256 << 10;

    private const int LEVELS = 64;

    private const int KEYS = 1000;

    public string $type;

    private Fields $of;

    /** @param array<string, mixed> $sent One that `isValid()` takes. */
    public function __construct(public array $sent)
    {
        $this->of = Fields::of($sent);
        $this->type = $this->of->text('type');
    }

    public static function isValid(mixed $sent): bool
    {
        if (! is_array($sent) || ! is_string($sent['type'] ?? null) || ! isset(self::PARTS[$sent['type']])) {
            return false;
        }
        [$type, $parts] = [$sent['type'], array_diff_key($sent, ['type' => true])];
        $isKey = fn (mixed $key): bool => is_int($key) || is_string($key);
        $checks = [
            'resource' => is_string(...),
            'id' => fn (mixed $id): bool => is_string($id) && Str::isUlid($id),
            'key' => $isKey,
            'parent' => $isKey,
            // Laravel turns the empty query of a list without filters to null.
            'query' => fn (mixed $query): bool => $query === null || is_string($query) && strlen($query) <= self::LONGEST_QUERY,
            'values' => fn (mixed $values): bool => is_array($values) && ($values === [] || ! array_is_list($values)),
            'selection' => self::isSelection(...),
        ];
        $required = ['record' => ['resource', 'key'], 'list' => ['resource', 'query'], 'selection' => ['resource', 'selection'], 'form' => ['resource', 'values'], 'screen' => ['id']];

        return array_diff(array_keys($parts), self::PARTS[$type]) === []
            && array_diff($required[$type], array_keys($parts)) === []
            && array_all($parts, fn (mixed $value, string $name): bool => $checks[$name]($value));
    }

    public static function isTooLarge(mixed $sent): bool
    {
        $selection = Fields::of(Fields::of($sent)->map('selection'));
        $json = json_encode($sent, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES, self::LEVELS);

        return $json === false || strlen($json) > self::BYTES || max(count($selection->texts('keys')), count($selection->texts('except'))) > self::KEYS;
    }

    private static function isSelection(mixed $selection): bool
    {
        if (! is_array($selection)) {
            return false;
        }
        $isKeys = fn (mixed $keys): bool => is_array($keys) && array_is_list($keys) && array_filter($keys, is_string(...)) === $keys;

        return isset($selection['keys'])
            ? $isKeys($selection['keys']) && array_diff(array_keys($selection), ['keys', 'versions']) === []
            : ($selection['all'] ?? null) === true && $isKeys($selection['except'] ?? []) && array_diff(array_keys($selection), ['all', 'except']) === [];
    }

    public function resource(): string
    {
        return $this->of->text('resource');
    }

    public function key(): ?string
    {
        return $this->text('key');
    }

    public function parent(): ?string
    {
        return $this->text('parent');
    }

    public function screen(): string
    {
        return $this->of->text('id');
    }

    public function query(): string
    {
        return ltrim($this->of->text('query'), '?');
    }

    /** @return array<string, mixed> */
    public function values(): array
    {
        return $this->of->map('values');
    }

    /** @return list<string>|null Null for a selection of every record that the list's query matches. */
    public function selected(): ?array
    {
        $selection = Fields::of($this->of->map('selection'));

        return isset($selection->values['keys']) ? $selection->texts('keys') : null;
    }

    /** What the prompt says of it, which names no record's words. */
    public function described(): string
    {
        return match ($this->type) {
            'record' => "a record of `{$this->resource()}`",
            'list' => "the list of `{$this->resource()}` as they see it",
            'selection' => "records that they selected in `{$this->resource()}`",
            'form' => "the form of `{$this->resource()}` that they are editing",
            default => "the screen {$this->screen()}",
        };
    }

    /**
     * What names it to the model beside its reading: never the whole address, which may hold more than the table's state,
     * nor a form's values, which only the reading tells.
     *
     * @return array<string, mixed>
     */
    public function identity(): array
    {
        $selection = Fields::of($this->of->map('selection'));

        return array_filter([
            'type' => $this->type,
            'id' => $this->type === 'screen' ? $this->screen() : null,
            'resource' => $this->type === 'screen' ? null : $this->resource(),
            'key' => $this->key(),
            'parent' => $this->parent(),
            'keys' => $this->type === 'selection' ? $this->selected() : null,
            ...($this->type === 'selection' && $this->selected() === null ? ['all' => true, 'except' => $selection->texts('except') ?: null] : []),
            ...($this->type === 'list' || $this->type === 'selection' && $this->selected() === null ? $this->tableState() : []),
        ], fn (mixed $part): bool => $part !== null);
    }

    /** @return array<string, mixed> The list's state, as `list-records` takes it. */
    public function tableState(): array
    {
        parse_str($this->query(), $asked);
        $asked = Fields::of($asked);

        return array_filter([
            'read' => $asked->textOr('tab'),
            'search' => $asked->textOr('search'),
            'filters' => $asked->map('filter'),
            'sort' => $asked->textOr('sort'),
            'group' => $asked->textOr('group'),
        ], fn (mixed $part): bool => $part !== null && $part !== '' && $part !== []);
    }

    private function text(string $name): ?string
    {
        $value = $this->sent[$name] ?? null;

        return is_string($value) || is_int($value) ? (string) $value : null;
    }
}
