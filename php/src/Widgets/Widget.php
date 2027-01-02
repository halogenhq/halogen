<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Action\Input;
use Halogen\Schema\Map;
use Halogen\Support\Name;
use Illuminate\Http\Request;

/**
 * A part of a dashboard, or of a resource's page. Extend `StatsOverviewWidget`, `ChartWidget`, `TableWidget`,
 * `CalendarWidget`, `PlannerWidget` or `CustomWidget`.
 *
 * @template-contravariant TFilters of Input = Input
 */
abstract class Widget
{
    /** The widget with what its page says of it. A list of widgets takes its class name where there is nothing to say. */
    final public static function make(): Placement
    {
        return new Placement(static::class);
    }

    /** What names it on its page and in the query string. */
    public function name(): string
    {
        return (new Name(class_basename(static::class)))->id();
    }

    /** @param Context<TFilters> $context */
    public function heading(Context $context): ?string
    {
        return null;
    }

    /** @param Context<TFilters> $context */
    public function description(Context $context): ?string
    {
        return null;
    }

    /** @internal */
    abstract public function component(): string;

    /**
     * @internal
     *
     * @param  Context<TFilters>  $context
     */
    abstract public function data(Context $context, Request $request): mixed;

    /** @internal Whether the data loads as the user scrolls to it. */
    public function isLoadedWhenVisible(): bool
    {
        return false;
    }

    /**
     * @internal
     *
     * @return Map<'full'|int>|null
     */
    public function defaultColumnSpan(): ?Map
    {
        return null;
    }
}
