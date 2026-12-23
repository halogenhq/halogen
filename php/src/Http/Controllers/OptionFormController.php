<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Form\OfferedRecords;
use Halogen\Http\Catalog;
use Halogen\Http\FormChoices;
use Halogen\Http\ListQuery;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordValues;
use Halogen\Http\RecordWriter;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\Http\StaleRecord;
use Halogen\Icons\IconDrawings;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Map;
use Halogen\Schema\OptionForm;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Inertia\Inertia;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/**
 * Creates and edits a related record from the field that chooses it. The related resource decides everything: its policy,
 * the fields that the user sees, its rules, its hooks and its events.
 *
 * @internal
 */
final readonly class OptionFormController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        private PanelResources $resources,
        private ResourceAccess $access,
        private FormChoices $choices,
        private RelatedRecords $related,
        private RecordForm $form,
        private RecordValues $values,
        private RecordWriter $writer,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function create(Request $request, string $field): JsonResponse
    {
        [$offered, $related] = $this->opened($request, $field, 'createOptionForm');
        $form = $offered->createForm() ?? $related->resolveForm();
        $fields = $this->form->fields($related, null, $offered->createForm());

        $schema = $form->toSchema($fields, $this->choices->grant());

        return response()->json(new OptionForm(
            downloadUrls: new Map,
            fileUrls: new Map,
            form: $schema,
            heading: $this->heading('resources.pages.create.title', ['label' => $related->modelLabel()]),
            optionLabels: $this->form->optionLabels($fields, null),
            resource: $related->slug(),
            resourceUrl: $this->resources->url($related, 'index'),
            iconNodes: IconDrawings::in($schema) ?? Absent::Property,
        ));
    }

    public function store(Request $request, string $field): Response
    {
        [$offered, $related] = $this->opened($request, $field, 'createOptionForm');
        $attributes = $this->form->validate($request, $related, null, $offered->createForm());
        if ($request->isAttemptingPrecognition()) {
            return $this->passed();
        }

        return $this->choose($offered, $related, $this->writer->create($related, $attributes));
    }

    public function edit(Request $request, string $field, string $key): JsonResponse
    {
        [$offered, $related] = $this->opened($request, $field, 'editOptionForm');
        $record = $this->find($offered, $related, $key);
        $fields = $this->form->fields($related, $record);
        $values = $this->values->form($related, $record, $fields);

        $schema = $related->resolveForm()->toSchema($fields, $this->choices->grant());

        return response()->json(new OptionForm(
            downloadUrls: new Map,
            fileUrls: new Map,
            form: $schema,
            heading: $this->heading('resources.pages.edit.title', ['title' => $related->modelLabel()]),
            optionLabels: $this->form->optionLabels($fields, $record),
            resource: $related->slug(),
            resourceUrl: $this->resources->url($related, 'index'),
            iconNodes: IconDrawings::in($schema) ?? Absent::Property,
            // The page around the modal has a version of its own record, so this one sends none.
            record: new Map(array_diff_key($values->attributes, ['version' => true])),
            recordKey: $this->routeKey($record),
        ));
    }

    public function update(Request $request, string $field, string $key): Response
    {
        [$offered, $related] = $this->opened($request, $field, 'editOptionForm');
        $record = $this->find($offered, $related, $key);
        if ($request->isAttemptingPrecognition()) {
            $this->form->validate($request, $related, $record);

            return $this->passed();
        }
        try {
            $saved = $this->writer->update($related, $record, $request);
        } catch (StaleRecord $stale) {
            throw new ConflictHttpException($stale->getMessage(), $stale);
        }

        return $this->choose($offered, $related, $saved);
    }

    /**
     * @param  'createOptionForm'|'editOptionForm'  $modal
     * @return array{OfferedRecords, \Halogen\Resource<Model>}
     */
    private function opened(Request $request, string $field, string $modal): array
    {
        return $this->choices->opened($this->resource, $field, $modal, ListQuery::text($request->query('parent')));
    }

    /** @param \Halogen\Resource<Model> $related */
    private function find(OfferedRecords $offered, Resource $related, string $key): Model
    {
        $record = RecordQuery::whereKeyIs($related->scopedQuery(), $offered->key, $key)->firstOrFail();
        $this->access->authorize($related, 'update', $record);

        return $record;
    }

    /** @param \Halogen\Resource<Model> $related */
    private function choose(OfferedRecords $offered, Resource $related, Model $record): Response
    {
        $option = $this->related->option($offered, $record->refresh());
        Inertia::flash('option', json_decode((string) json_encode($option, JSON_THROW_ON_ERROR), true));

        return redirect()->back(fallback: $this->resources->url($this->resource, 'index'));
    }

    /** @param array<string, string> $names */
    private function heading(string $message, array $names): string
    {
        return Str::ucfirst(Catalog::current()->message($message, $names));
    }

    private function routeKey(Model $record): string|Absent
    {
        $key = $record->getRouteKey();

        return is_scalar($key) ? (string) $key : Absent::Property;
    }

    private function passed(): Response
    {
        return response()->noContent(headers: ['Precognition' => 'true', 'Precognition-Success' => 'true']);
    }
}
