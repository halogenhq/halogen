<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\IconPicker;
use Halogen\Form\MorphKey;
use Halogen\Form\OfferedRecords;
use Halogen\Form\Select;
use Halogen\Http\FormChoices;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTables;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\Icons\IconDrawings;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Table\Filter;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/**
 * The options that the server finds for a field or a filter, as the user types.
 *
 * @internal
 */
final readonly class OptionsController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        PanelResources $resources,
        private ResourceAccess $access,
        private RelatedRecords $related,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function field(Request $request, FormChoices $choices, string $field): JsonResponse
    {
        $choice = $choices->field($this->resource, $field);
        $asked = $request->query('parent');
        $parents = array_values(array_map(fn (mixed $parent): string => ListQuery::text($parent) ?? '', is_array($asked) ? $asked : [$asked]));
        $search = ListQuery::text($request->query('search'));
        $offered = $choice instanceof ChoosesRecords ? $choice->relatedRecords($parents[0] ?? null) : null;
        if ($offered !== null) {
            $record = ListQuery::text($request->query('record'));

            return response()->json($request->query->has('page') && $offered->parent === null
                ? $this->related->page($offered, $search, ListQuery::whole($request->query('page')) ?? 1, $record)->withQueryString()
                : $this->related->options($offered, $search, $record));
        }
        abort_unless($choice instanceof IconPicker || $choice instanceof MorphKey || $choice instanceof Select && $choice->findsOptions(), 404);
        if (! $this->access->allows($this->resource, 'viewAny') && ! $this->access->allows($this->resource, 'create')) {
            throw new AuthorizationException;
        }
        $values = $request->query('values');

        return response()->json(match (true) {
            $choice instanceof IconPicker => IconDrawings::options($choice->offered(), $search ?? '', ListQuery::whole($request->query('page')) ?? 1),
            // Without a type, or for one that the field doesn't offer.
            $choice instanceof MorphKey => [],
            is_array($values) && $choice->searches() => $choice->labelled($this->keys($values)),
            default => $choice->find($search ?? '', $parents),
        });
    }

    public function filter(Request $request, ListTables $tables, string $filter): JsonResponse
    {
        $this->access->authorize($this->resource, 'viewAny');
        $title = array_find($tables->of($this->resource)->filters, fn (Filter $one): bool => $one->name === $filter)?->column;
        abort_unless($title instanceof RelatedColumn, 404);
        $offered = OfferedRecords::of($title);
        if ($this->related->resourceOf($offered) === null) {
            throw new AuthorizationException;
        }
        $keys = $request->query('values');

        return response()->json(is_array($keys)
            ? $this->related->chosen($offered, $this->keys($keys))
            : $this->related->options($offered, ListQuery::text($request->query('search'))));
    }

    /**
     * @param  array<mixed>  $values
     * @return list<string>
     */
    private function keys(array $values): array
    {
        return array_slice(array_values(array_filter(array_map(ListQuery::text(...), $values), is_string(...))), 0, RelatedRecords::LIMIT);
    }
}
