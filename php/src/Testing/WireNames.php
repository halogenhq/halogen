<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Action\BuiltinAction;
use Halogen\Action\Definition;
use Halogen\Action\HasDefinition;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;

/**
 * The names under which a page holds what a test names by its class, its column or its record.
 *
 * @internal
 */
final class WireNames
{
    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public static function action(UrlAction|string $action): string
    {
        if ($action instanceof UrlAction) {
            return (new Name($action->id))->id();
        }
        if (is_subclass_of($action, BuiltinAction::class)) {
            return $action::make()->builtin();
        }
        if (! is_subclass_of($action, HasDefinition::class)) {
            return $action;
        }
        $handler = app($action);

        return ($handler instanceof HasDefinition ? $handler->definition(new Definition)->name : null) ?? (new Name(class_basename($action)))->id();
    }

    public static function footer(string $parent, string $action): string
    {
        return self::action($parent).'.'.self::action($action);
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $column */
    public static function column(Column|RelatedColumn|string $column): string
    {
        return is_string($column) ? $column : $column->name();
    }

    public static function key(Model|int|string $record): string
    {
        $key = $record instanceof Model ? $record->getRouteKey() : $record;

        return is_scalar($key) ? (string) $key : '';
    }

    /** The key as a part of an address, where a slash or a question mark would end it. */
    public static function segment(Model|int|string $record): string
    {
        return rawurlencode(self::key($record));
    }

    /** The value of a select's option. */
    public static function option(Model|int|string $record): string
    {
        $key = $record instanceof Model ? $record->getKey() : $record;

        return is_scalar($key) ? (string) $key : '';
    }

    /**
     * @param  array<Model|int|string>  $records
     * @return list<string>
     */
    public static function keys(array $records): array
    {
        return array_map(self::key(...), array_values($records));
    }

    /**
     * What a run on the records sends.
     *
     * @param  array<Model|int|string>  $records
     * @param  array<string>  $versions  By key.
     * @param  array<string, mixed>  $input
     * @return array<string, mixed>
     */
    public static function selection(array $records, array $versions, array $input): array
    {
        $keys = self::keys($records);

        return ['keys' => $keys, 'versions' => (object) array_replace(array_fill_keys($keys, '*'), $versions), 'input' => (object) $input];
    }
}
