<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Closure;
use Halogen\Action\Input;
use Halogen\Action\Page;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\TableQuery;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * Where a widget shows, and what its page and its user ask of it.
 *
 * @template-covariant TFilters of Input = Input
 */
final readonly class Context
{
    /**
     * @param  TFilters  $filters  Those of the dashboard.
     * @param  Page|null  $page  The resource's page, and null on a dashboard.
     * @param  Model|null  $subject  The record of a View or an edit page.
     * @param  string  $filter  The chart's choice of its `filters()`.
     * @param  (Closure(): TableQuery)|null  $list
     * @param  \Halogen\Resource<*>|null  $resource  The one that the page is of, under the parent in its URL.
     */
    public function __construct(
        public Input $filters = new NoFilters,
        public ?Page $page = null,
        /** @internal */
        public ?Model $subject = null,
        public string $filter = '',
        /** @internal */
        public ?string $range = null,
        private ?Closure $list = null,
        private ?Resource $resource = null,
    ) {}

    /**
     * The record of the page, which the user may see.
     *
     * @template TModel of Model
     *
     * @param  class-string<TModel>  $model
     * @return TModel
     */
    public function record(string $model): Model
    {
        return $this->subject instanceof $model ? $this->subject : throw new LogicException("The widget reads a record of {$model}, and its page has none.");
    }

    /** The search, the sort and the filters of the list that the widget shows with. */
    public function tableQuery(): ?TableQuery
    {
        return $this->list === null ? null : ($this->list)();
    }

    /**
     * The records that the user reaches: those of the tenant, narrowed as the model's resource does. A nested
     * resource's own pages reach those of their parent alone.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public function scope(Builder $query): Builder
    {
        $model = $query->getModel()::class;
        $resource = $this->resource?->model() === $model ? $this->resource : app(PanelResources::class)->ofModel($model);

        if ($resource === null) {
            return app(PanelDefinition::class)->tenant === null
                ? $query
                : throw new LogicException("No resource of the panel says which {$model} belongs to the tenant. Add one, or compute the figure from a model that has one.");
        }

        /** @var \Halogen\Resource<TModel> $resource */
        return $resource->scoped($query);
    }

    /**
     * @internal
     *
     * @return self<TFilters>
     */
    public function picking(string $filter, ?string $range): self
    {
        return new self($this->filters, $this->page, $this->subject, $filter, $range, $this->list, $this->resource);
    }

    /** @internal */
    public function recordKey(): ?string
    {
        $key = $this->subject?->getKey();

        return is_scalar($key) ? (string) $key : null;
    }
}
