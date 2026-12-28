<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Action\Input;
use Halogen\Schema\Map;
use Halogen\Schema\StatsOverview as Schema;
use Illuminate\Http\Request;

/**
 * A row of figures.
 *
 * @template-contravariant TFilters of Input = Input
 *
 * @extends Widget<TFilters>
 */
abstract class StatsOverviewWidget extends Widget
{
    /** @param Context<TFilters> $context */
    abstract public function content(Context $context): StatsOverview;

    /** @internal */
    final public function component(): string
    {
        return 'StatsOverviewWidget';
    }

    /** @internal */
    final public function data(Context $context, Request $request): Schema
    {
        return $this->content($context)->toSchema($context->range);
    }

    /** @internal */
    final public function defaultColumnSpan(): Map
    {
        return new Map(['default' => 'full']);
    }
}
