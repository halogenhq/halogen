<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Action\Input;
use Halogen\Schema\Chart as Schema;
use Halogen\Schema\ChartFilter;
use Halogen\Schema\ChartFilterOption;
use Illuminate\Http\Request;

/**
 * A chart, whose data loads as the user scrolls to it.
 *
 * @template-contravariant TFilters of Input = Input
 *
 * @extends Widget<TFilters>
 */
abstract class ChartWidget extends Widget
{
    /** @param Context<TFilters> $context */
    abstract public function content(Context $context): Chart;

    /**
     * What the user picks above the chart, such as its period, by the value that `$context->filter` has. It opens on the
     * first.
     *
     * @return array<string, string> The label of each value.
     */
    public function filters(): array
    {
        return [];
    }

    /** @internal */
    final public function component(): string
    {
        return 'ChartWidget';
    }

    /** @internal */
    final public function data(Context $context, Request $request): Schema
    {
        $filters = $this->filters();
        $options = array_map(fn (string $label, int|string $value): ChartFilterOption => new ChartFilterOption($label, (string) $value), $filters, array_keys($filters));

        return $this->content($context)->toSchema($options === [] ? null : new ChartFilter($options, $context->filter));
    }

    /** @internal */
    final public function isLoadedWhenVisible(): bool
    {
        return true;
    }
}
