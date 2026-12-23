<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Form\Field;
use Halogen\Form\FormState;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/**
 * Runs what a live field does to the others, for a user who may save the form.
 *
 * @internal
 */
final readonly class FormStateController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(PanelResources $resources, private ResourceAccess $access, private RecordForm $form, #[RouteParameter('resource')] string $resource)
    {
        $this->resource = $resources->get($resource);
    }

    public function __invoke(Request $request): JsonResponse
    {
        $request->validate(['action' => 'required|in:create,update', 'field' => 'required|string', 'state' => 'array']);
        $isCreate = $request->string('action')->value() === 'create';
        $key = $request->input('key');
        $record = $isCreate ? null : RecordQuery::ofRoute($this->resource, is_scalar($key) ? (string) $key : '')->firstOrFail();
        $this->access->authorize($this->resource, $isCreate ? 'create' : 'update', $record);

        $operation = $isCreate ? Operation::Create : Operation::Edit;
        $fields = array_filter($this->form->fields($this->resource, $record), fn (Field $field): bool => $field->showsOn($operation));
        $fields = array_combine(array_map(fn (Field $field): string => $field->name(), $fields), $fields);
        $field = $fields[$request->string('field')->value()] ?? null;
        $hook = $field?->afterStateUpdated;
        abort_if($field === null || $hook === null, 404);
        if (! $field->writesOn($operation)) {
            throw new AuthorizationException;
        }
        /** @var array<string, mixed> $values */
        $values = $request->array('state');
        $state = new FormState($operation, $this->form, $this->resource, $fields, array_intersect_key($values, $fields));
        $hook($state);

        return response()->json($state->patch());
    }
}
