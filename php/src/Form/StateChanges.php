<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\FieldPatch;
use Halogen\Schema\FormStatePatch;
use Halogen\Schema\Map;
use Halogen\Schema\SelectOption;
use Illuminate\Support\Arr;
use Illuminate\Support\Str;

/**
 * What the hooks of one request changed in a form, by the paths of its fields. They name an item by its place in what the
 * browser sent, and an added one as in `speakers.+1`, whatever the hooks add and remove around it.
 *
 * @internal
 */
final class StateChanges
{
    /** @var array<string, mixed> With what each added item starts with, by the item's path. */
    private array $values = [];

    /** @var array<string, array{disabled?: bool, hidden?: bool, options?: list<SelectOption>, required?: bool}> */
    private array $fields = [];

    /** @var array<string, array{before: list<int|string>, now: list<int|string>}> The items of each list that the hooks added to or removed from. */
    private array $items = [];

    private int $added = 0;

    public function set(string $path, mixed $value): void
    {
        // The items of a list that is set whole are other ones.
        $this->forget($path);
        $this->values[$path] = $value;
    }

    /** @param array{disabled?: bool, hidden?: bool, options?: list<SelectOption>, required?: bool} $change */
    public function show(string $path, array $change): void
    {
        $this->fields[$path] = [...$this->fields[$path] ?? [], ...$change];
    }

    /**
     * @param  list<int|string>  $held  The items that the list holds.
     * @param  array<string, mixed>  $start
     */
    public function add(string $list, array $held, array $start): string
    {
        $item = '+'.++$this->added;
        $this->items[$list] = ['before' => $this->items[$list]['before'] ?? $held, 'now' => [...$held, $item]];
        $this->values["{$list}.{$item}"] = $start;

        return $item;
    }

    /** @param list<int|string> $held */
    public function remove(string $list, array $held, int|string $item): void
    {
        $this->forget("{$list}.{$item}");
        $this->items[$list] = ['before' => $this->items[$list]['before'] ?? $held, 'now' => array_values(array_filter($held, fn (int|string $one): bool => $one !== $item))];
    }

    /**
     * The values of the form, or of the item at a path as in `speakers.0.`, under what the hooks changed. A list holds each
     * item under its name here.
     *
     * @param  array<string, mixed>  $values
     * @return array<string, mixed>
     */
    public function over(array $values, string $path): array
    {
        foreach ($this->values as $set => $value) {
            if (str_starts_with($set, $path)) {
                Arr::set($values, substr($set, strlen($path)), $value);
            }
        }
        foreach ($this->items as $list => ['now' => $now]) {
            if (str_starts_with($list, $path)) {
                $held = Arr::get($values, $at = substr($list, strlen($path)));
                Arr::set($values, $at, array_intersect_key(is_array($held) ? $held : [], array_flip($now)));
            }
        }

        /** @var array<string, mixed> */
        return $values;
    }

    /** The value of a field, whose lists hold their items in order. */
    public function listed(string $path, mixed $value): mixed
    {
        $lists = array_filter(array_keys($this->items), fn (string $list): bool => $list === $path || self::isIn($list, $path));
        usort($lists, fn (string $one, string $other): int => strlen($other) <=> strlen($one));
        $held = ['value' => $value];
        foreach ($lists as $list) {
            $at = 'value'.substr($list, strlen($path));
            $items = Arr::get($held, $at);
            Arr::set($held, $at, is_array($items) ? array_values($items) : []);
        }

        return $held['value'];
    }

    public function toPatch(): FormStatePatch
    {
        // A list that a hook set whole goes whole, with the items that a hook then added.
        $whole = array_filter(array_keys($this->values), fn (string $set): bool => ! self::isItem($set) && array_any(array_keys($this->items), fn (string $list): bool => $list === $set || self::isIn($list, $set)));
        $isInWhole = fn (string $path): bool => array_any($whole, fn (string $set): bool => self::isIn($path, $set));
        $all = $this->over([], '');
        $state = [];
        foreach ($this->values as $path => $value) {
            if (! self::isItem($path) && ! $isInWhole($path)) {
                $state[$this->placed($path)] = in_array($path, $whole, true) ? $this->listed($path, Arr::get($all, $path)) : $value;
            }
        }
        $fields = [];
        foreach ($this->fields as $path => $change) {
            $fields[$this->placed($path)] = new FieldPatch(...$change);
        }
        $items = [];
        foreach ($this->items as $list => ['before' => $before, 'now' => $now]) {
            if ($before !== $now && ! in_array($list, $whole, true) && ! $isInWhole($list)) {
                $items[$this->placed($list)] = array_map(fn (int|string $item): ?int => is_int($item) ? $item : null, $now);
            }
        }

        return new FormStatePatch(
            fields: $fields === [] ? Absent::Property : new Map($fields),
            items: $items === [] ? Absent::Property : new Map($items),
            state: $state === [] ? Absent::Property : new Map($state),
        );
    }

    /** The path whose items go by the places that they have now. */
    private function placed(string $path): string
    {
        $placed = [];
        $around = [];
        foreach (explode('.', $path) as $segment) {
            $now = $this->items[implode('.', $around)]['now'] ?? null;
            $placed[] = $now === null ? $segment : (string) array_search($segment, array_map(strval(...), $now), true);
            $around[] = $segment;
        }

        return implode('.', $placed);
    }

    private function forget(string $path): void
    {
        $isKept = fn (string $one): bool => $one !== $path && ! self::isIn($one, $path);
        $this->values = array_filter($this->values, $isKept, ARRAY_FILTER_USE_KEY);
        $this->fields = array_filter($this->fields, fn (string $one): bool => ! self::isIn($one, $path), ARRAY_FILTER_USE_KEY);
        $this->items = array_filter($this->items, $isKept, ARRAY_FILTER_USE_KEY);
    }

    private static function isIn(string $path, string $around): bool
    {
        return str_starts_with($path, "{$around}.");
    }

    private static function isItem(string $path): bool
    {
        return str_starts_with(Str::afterLast($path, '.'), '+');
    }
}
