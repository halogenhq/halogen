<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Form\FieldValue;
use Halogen\Form\FormLevel;
use Halogen\Form\FormState;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Str;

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
        /** @var array<string, mixed> $values */
        $values = $request->array('state');
        [$chain, $levels] = $this->find($seen, $values, $request->string('field')->value(), $operation);
        $hook = $chain === [] ? null : $chain[count($chain) - 1]->afterStateUpdated;
        abort_if($levels === [] || $hook === null, 404);
        if (array_any($chain, fn (Field $field): bool => ! $field->writesOn($operation))) {
            throw new AuthorizationException;
        }
        $state = new FormState($operation, $this->form, $resource, $levels[0]);
        $hook($state);
        // The change of an item is one of its list too.
        foreach (array_reverse(array_slice($chain, 0, -1)) as $depth => $list) {
            $state = $state->at($levels[$depth + 1]);
            if ($list->afterStateUpdated !== null) {
                ($list->afterStateUpdated)($state);
            }
        }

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
        /** @var array<string, mixed> $values */
        $values = $request->array('state');

        return new FormState($operation, $this->form, $resource, $this->level($seen, $values, $operation));
    }

    /**
     * The field at a path, as in `speakers.0.name`, after the lists that hold it, and the levels that its hook reads.
     *
     * @param  list<Field>  $seen
     * @param  array<string, mixed>  $values
     * @param  class-string|null  $item
     * @return array{list<Field>, list<FormLevel>} The levels from the field's own to the form's.
     */
    private function find(array $seen, array $values, string $asked, Operation $operation, string $path = '', ?string $item = null, ?FormLevel $around = null): array
    {
        $level = $this->level($seen, $values, $operation, $path, $item, $around);
        foreach ($level->fields as $name => $field) {
            if ($name === $asked) {
                return [[$field], [$level]];
            }
            if (! $field instanceof ListField || ! str_starts_with($asked, "{$name}.")) {
                continue;
            }
            $items = $field->itemsIn($level->values[$name] ?? null);
            $index = $field instanceof RelatedRecord ? 0 : Str::before(substr($asked, strlen($name) + 1), '.');
            $held = $items[$index] ?? null;
            $form = $field->itemForm($held);
            $under = $form?->path($name, $index) ?? '';
            if ($form !== null && is_array($held) && str_starts_with($asked, $under)) {
                [$chain, $levels] = $this->find($form->fields, $form->around($level->values) + $form->values($held), substr($asked, strlen($under)), $operation, $path.$under, $form->class, $field instanceof RelatedRecord ? $level : null);

                return $chain === [] ? [[], []] : [[$field, ...$chain], [...$levels, $level]];
            }
        }

        return [[], []];
    }

    /**
     * @param  list<Field>  $seen
     * @param  array<string, mixed>  $values
     * @param  class-string|null  $item
     */
    private function level(array $seen, array $values, Operation $operation, string $path = '', ?string $item = null, ?FormLevel $around = null): FormLevel
    {
        $shown = array_filter($seen, fn (Field $field): bool => $field->showsOn($operation));
        $fields = array_combine(array_map(fn (Field $field): string => $field->name(), $shown), $shown);

        return new FormLevel($fields, array_filter($values, fn (string $name): bool => isset($fields[$name]) || str_starts_with($name, FieldValue::OUTER), ARRAY_FILTER_USE_KEY), $path, $item, $around);
    }
}
