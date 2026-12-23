<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Form\FormState;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/**
 * Runs what a live field does to the others.
 *
 * @internal
 */
final readonly class LiveForm
{
    public function __construct(private RecordForm $form) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $seen  Those of the form that the user sees.
     *
     * @throws AuthorizationException
     */
    public function answer(Request $request, Resource $resource, array $seen, Operation $operation): JsonResponse
    {
        $request->validate(['field' => 'required|string']);
        $fields = $this->shown($seen, $operation);
        $field = $fields[$request->string('field')->value()] ?? null;
        $hook = $field?->afterStateUpdated;
        abort_if($field === null || $hook === null, 404);
        if (! $field->writesOn($operation)) {
            throw new AuthorizationException;
        }
        $state = $this->state($request, $resource, $seen, $operation);
        $hook($state);

        return response()->json($state->patch());
    }

    /**
     * What the browser holds of the form that the user sees.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $seen
     */
    public function state(Request $request, Resource $resource, array $seen, Operation $operation): FormState
    {
        $request->validate(['state' => 'array']);
        $fields = $this->shown($seen, $operation);
        /** @var array<string, mixed> $values */
        $values = $request->array('state');

        return new FormState($operation, $this->form, $resource, $fields, array_intersect_key($values, $fields));
    }

    /**
     * @param  list<Field>  $seen
     * @return array<string, Field>
     */
    private function shown(array $seen, Operation $operation): array
    {
        $shown = array_filter($seen, fn (Field $field): bool => $field->showsOn($operation));

        return array_combine(array_map(fn (Field $field): string => $field->name(), $shown), $shown);
    }
}
