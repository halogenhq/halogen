<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\FormTree;
use Halogen\Http\FieldOptions;
use Halogen\Http\FormChoices;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTables;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\RelatedValues\OffersOptions;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Filter;
use Halogen\Table\FormFilter;
use Halogen\Table\SelectFilter;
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

    public function field(Request $request, FormChoices $choices, FieldOptions $options, RecordForm $form, string $field): JsonResponse
    {
        $operation = FormChoices::operation($this->resource, $request);
        [$offered] = FormChoices::chain($this->resource->resolveForm()->fields, $field, $operation) ?: [null];
        if ($offered?->related instanceof OffersOptions) {
            return $this->offered($request, $form, $offered->related, $field);
        }
        $choice = $choices->field($this->resource, $field, $operation);
        // Related records are asked about by their own resource.
        if (! ($choice instanceof ChoosesRecords && $choice->relatedRecords(FieldOptions::parents($request)[0] ?? null) !== null)
            && FieldOptions::offers($choice) && ! $this->access->allows($this->resource, 'viewAny') && ! $this->access->allows($this->resource, 'create')) {
            throw new AuthorizationException;
        }

        return $options->answer($request, $choice);
    }

    /**
     * What a related value offers for the record that the page shows, or for a new one. A list that the user may only read
     * names its options too.
     *
     * @param  OffersOptions<Model>  $value
     */
    private function offered(Request $request, RecordForm $form, OffersOptions $value, string $field): JsonResponse
    {
        $key = ListQuery::text($request->query('record'));
        $record = $key === null ? null : RecordQuery::ofRoute($this->resource, $key)->firstOrFail();
        $allowed = $record === null
            ? $this->access->allows($this->resource, 'viewAny') || $this->access->allows($this->resource, 'create')
            : $this->access->allows($this->resource, 'view', $record) || $this->access->allows($this->resource, 'update', $record);
        if (! $allowed || ! array_any($form->fields($this->resource, $record), fn (Field $one): bool => $one->name() === $field)) {
            throw new AuthorizationException;
        }

        return response()->json($value->options($record)->toSchema());
    }

    public function filter(Request $request, ListTables $tables, string $filter): JsonResponse
    {
        $this->access->authorize($this->resource, 'viewAny');
        $found = array_find($tables->of($this->resource)->filters, fn (Filter $one): bool => $one->name === $filter);
        abort_unless($found instanceof SelectFilter, 404);
        $search = ListQuery::text($request->query('search'));
        $keys = $request->query('values');
        $keys = is_array($keys) ? ListQuery::texts($keys) : null;
        $offered = $found->offeredRecords();
        if ($offered === null) {
            $options = $keys === null ? $found->found($search ?? '') : $found->labelled($keys);
            abort_if($options === null || ! $found->findsOptions(), 404);

            return response()->json($options);
        }
        $this->related->authorized($offered);

        return response()->json($keys === null ? $this->related->options($offered, $search) : $this->related->chosen($offered, $keys));
    }

    /** The options of a field of a filter's form. */
    public function filterField(Request $request, ListTables $tables, FieldOptions $options, string $filter, string $field): JsonResponse
    {
        $this->access->authorize($this->resource, 'viewAny');
        $found = array_find($tables->of($this->resource)->filters, fn (Filter $one): bool => $one->name === $filter);
        abort_unless($found instanceof FormFilter && FormTree::chain($found->form()->fields, $field) !== [], 404);
        $chain = FormChoices::chain($found->shownFields(), $field, Operation::Create);
        if ($chain === [] || array_any($chain, fn (Field $one): bool => ! $one->writesOn(Operation::Create))) {
            throw new AuthorizationException;
        }

        return $options->answer($request, $chain[count($chain) - 1]);
    }
}
