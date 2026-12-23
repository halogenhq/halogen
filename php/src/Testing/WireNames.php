<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Action\BoundActions;
use Halogen\Action\BuiltinAction;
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
        if (! $handler instanceof HasDefinition) {
            return $action;
        }
        /** @var class-string<Model> $model */
        $model = $handler->model();

        return BoundActions::of([$action], $model, app())->all()[0]->name;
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
}
