<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Form\Select;
use Halogen\Resource;
use Halogen\Schema\Map;
use Illuminate\Contracts\Validation\Factory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Str;

/**
 * The fields of a resource's form that the user sees, which are the only ones that a write reads.
 *
 * @internal
 */
final readonly class RecordForm
{
    public function __construct(private ResourceAccess $access, private Factory $validator, private RelatedRecords $related) {}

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
        $rules = $names = $defaults = [];
        foreach ($this->fields($resource, $record) as $field) {
            $names[$field->name()] = Str::lcfirst($field->label());
            $rules[$field->name()] = [
                'bail',
                ...($record === null ? [] : ['sometimes']),
                $field->isRequired ? 'required' : 'nullable',
                ...$field->rules(),
                ...($field instanceof Select ? [$this->related->rule($field, $record)] : []),
            ];
            $defaults += $record === null ? $field->defaults() : [];
        }

        /** @var array<string, mixed> $values */
        $values = $this->validator->make($request->only(array_keys($rules)), $rules, attributes: $names)->validate();

        return $values + $defaults;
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
