<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Map;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;

/**
 * Records of a resource, in its table. Only those who may list them see it.
 *
 * @template TModel of Model
 *
 * @template-contravariant TFilters of Input = Input
 *
 * @extends Widget<TFilters>
 */
abstract class TableWidget extends Widget
{
    /** @var class-string<\Halogen\Resource<TModel>> */
    protected string $resource;

    /**
     * Which of the records, and how many.
     *
     * @param  Context<TFilters>  $context
     * @param  WidgetTable<TModel>  $table
     * @param  Columns<TModel>  $columns
     * @return WidgetTable<TModel>
     */
    abstract public function content(Context $context, WidgetTable $table, Columns $columns): WidgetTable;

    /**
     * @internal
     *
     * @return class-string<\Halogen\Resource<TModel>>
     */
    final public function resource(): string
    {
        return $this->resource;
    }

    final public function component(): string
    {
        return 'TableWidget';
    }

    /** @return array<string, mixed> */
    final public function data(Context $context, Request $request): array
    {
        /** @var \Halogen\Resource<Model> $resource */
        $resource = app(PanelResources::class)->get($this->resource);
        /** @var Columns<TModel> $columns */
        $columns = new Columns($resource->model());
        /** @var WidgetTable<Model> $table */
        $table = $this->content($context, new WidgetTable($columns), $columns);

        return app(WidgetTables::class)->of($resource, $table, $this->name(), $request);
    }

    final public function defaultColumnSpan(): Map
    {
        return new Map(['default' => 'full']);
    }
}
