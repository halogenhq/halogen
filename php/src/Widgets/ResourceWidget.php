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
 * Records of a resource. Only those who may list them see it.
 *
 * @template TModel of Model
 *
 * @template-contravariant TFilters of Input = Input
 *
 * @extends Widget<TFilters>
 *
 * @internal
 */
abstract class ResourceWidget extends Widget
{
    /** @var class-string<\Halogen\Resource<TModel>> */
    protected string $resource;

    /**
     * @param  Context<TFilters>  $context
     * @param  Columns<TModel>  $columns
     * @return WidgetTable<TModel>
     */
    abstract protected function shown(Context $context, Columns $columns): WidgetTable;

    /**
     * @internal
     *
     * @return class-string<\Halogen\Resource<TModel>>
     */
    final public function resource(): string
    {
        return $this->resource;
    }

    /** @return array<string, mixed> */
    final public function data(Context $context, Request $request): array
    {
        /** @var \Halogen\Resource<Model> $resource */
        $resource = app(PanelResources::class)->get($this->resource);
        /** @var Columns<TModel> $columns */
        $columns = new Columns($resource->model());
        /** @var WidgetTable<Model> $table */
        $table = $this->shown($context, $columns);

        return app(WidgetTables::class)->of($resource, $table, $this->name(), $request);
    }

    final public function defaultColumnSpan(): Map
    {
        return new Map(['default' => 'full']);
    }
}
