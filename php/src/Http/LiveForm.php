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
        $request->validate(['field' => 'required|string', 'state' => 'array']);
        $shown = array_filter($seen, fn (Field $field): bool => $field->showsOn($operation));
        $fields = array_combine(array_map(fn (Field $field): string => $field->name(), $shown), $shown);
        $field = $fields[$request->string('field')->value()] ?? null;
        $hook = $field?->afterStateUpdated;
        abort_if($field === null || $hook === null, 404);
        if (! $field->writesOn($operation)) {
            throw new AuthorizationException;
        }
        /** @var array<string, mixed> $values */
        $values = $request->array('state');
        $state = new FormState($operation, $this->form, $resource, $fields, array_intersect_key($values, $fields));
        $hook($state);

        return response()->json($state->patch());
    }
}
