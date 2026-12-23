<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Form\FieldStates;
use Halogen\Form\FormValues;
use Halogen\Form\Select;
use Halogen\Resource;
use Halogen\Schema\FieldBase;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Contracts\Validation\Factory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder;
use Illuminate\Http\Request;
use Illuminate\Support\Arr;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Rules\Unique;
use Illuminate\Validation\ValidationException;
use SensitiveParameter;

/**
 * The fields of a resource's form that the user sees, which are the only ones that a write reads.
 *
 * @internal
 */
final readonly class RecordForm
{
    public function __construct(private ResourceAccess $access, private Factory $validator, private RelatedRecords $related, private RecordValues $values, private TenantOwnership $tenant) {}

    /**
     * @param  Resource<*>  $resource
     * @return list<Field>
     */
    public function fields(Resource $resource, ?Model $record): array
    {
        return array_values(array_filter(
            $resource->resolveForm()->fields,
            fn (Field $field): bool => $this->access->shows($resource, $field, $record),
        ));
    }

    /**
     * An update may leave a field out, which keeps its value.
     *
     * @param  Resource<*>  $resource
     * @return array<string, mixed>
     */
    public function validate(Request $request, Resource $resource, ?Model $record): array
    {
        return $this->check($resource, $this->fields($resource, $record), $request->all(), $record);
    }

    /**
     * The values that a create of the fields would write, from what a modal sent.
     *
     * @param  Resource<*>  $resource
     * @param  list<Field>  $fields  Those that the user sees.
     * @param  array<mixed>  $sent
     * @return array<string, mixed>
     */
    public function check(Resource $resource, array $fields, #[SensitiveParameter] array $sent, ?Model $record = null): array
    {
        $operation = $record === null ? Operation::Create : Operation::Edit;
        $fields = array_filter($fields, fn (Field $field): bool => $field->writesOn($operation));
        $names = array_map(fn (Field $field): string => $field->name(), $fields);
        $fields = array_combine($names, $fields);

        $stored = $record === null ? [] : $this->values->fields($record, array_values($fields));
        /** @var array<string, mixed> $sent */
        $sent = array_intersect_key($sent, $fields);
        if ($record === null) {
            $sent += array_merge([], ...array_map(fn (Field $field): array => $field->defaults(), array_values($fields)));
        }
        $states = FieldStates::resolve(array_map(fn (Field $field): FieldBase => $field->base(), array_values($fields)), new FormValues($sent + $stored));
        if ($states->unsettled !== []) {
            throw ValidationException::withMessages(Arr::mapWithKeys($states->unsettled, fn (string $name): array => [
                $name => Catalog::current()->message('validation.unsettled', ['attribute' => $fields[$name]->attribute()]),
            ]));
        }
        $fields = array_diff_key($fields, array_flip($states->excluded));
        $sent = array_intersect_key($sent, $fields);

        $rules = [];
        foreach ($fields as $name => $field) {
            $isRequired = $field->requiresOn($operation) || in_array($name, $states->required, true);
            $keepsValue = $record !== null && ! (in_array($name, $states->required, true) && blank($stored[$name] ?? null));
            $rules[$name] = [
                'bail',
                ...($keepsValue ? ['sometimes'] : []),
                $isRequired ? 'required' : 'nullable',
                ...$field->rules(),
                ...($field instanceof Select ? [$this->related->rule($field, $record)] : []),
                ...($field->isUnique ? [$this->unique($resource, $name, $record)] : []),
            ];
        }
        /** @var array<string, mixed> $validated */
        $validated = $this->validator->make($sent, $rules, attributes: array_map(fn (Field $field): string => $field->attribute(), $fields))->validate();

        $values = [];
        foreach ($validated as $name => $value) {
            $field = $fields[$name];
            $isBlank = $value === null || $value === '';
            if (! $isBlank || ! $field->isWriteOnly()) {
                $values[$name] = $isBlank ? $field->blank() : $field->dehydrate($value);
            }
        }

        return $values;
    }

    /** @param Resource<*> $resource */
    private function unique(Resource $resource, string $column, ?Model $record): Unique
    {
        $rule = Rule::unique($resource->model(), $column);
        if ($this->tenant->keepsToTenant($resource)) {
            // A value that another tenant has is free, and the error would tell of it. A record in the trash still has its own.
            $owned = $this->tenant->scope($resource, (new ($resource->model()))->newQueryWithoutScopes());
            $key = $owned->getModel()->getQualifiedKeyName();
            $rule->where(fn (Builder $query) => $query->whereIn($key, $owned->select($key)->toBase()));
        }

        return $record === null ? $rule : $rule->ignore($record);
    }

    /**
     * The titles of the records that the relationship fields hold.
     *
     * @param  list<Field>  $fields
     * @return Map<string>
     */
    public function optionLabels(array $fields, ?Model $record): Map
    {
        $labels = [];
        foreach ($fields as $field) {
            if ($field instanceof Select && $record !== null) {
                $labels[$field->name()] = $this->related->title($field, $record);
            }
        }

        return new Map(array_filter($labels, fn (?string $label): bool => $label !== null));
    }
}
