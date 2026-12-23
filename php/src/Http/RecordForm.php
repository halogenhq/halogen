<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\FieldStates;
use Halogen\Form\Form;
use Halogen\Form\FormValues;
use Halogen\Form\IconPicker;
use Halogen\Form\MorphKey;
use Halogen\Form\Select;
use Halogen\Icons\IconDrawings;
use Halogen\Resource;
use Halogen\Schema\FieldBase;
use Halogen\Schema\IconElement;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\SelectOption;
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
     * @param  ?Form  $form  A form of some of the resource's fields, in place of its own.
     * @return list<Field>
     */
    public function fields(Resource $resource, ?Model $record, ?Form $form = null): array
    {
        $own = array_filter($resource->resolveForm()->fields, fn (Field $field): bool => $this->access->shows($resource, $field, $record));
        if ($form === null) {
            return array_values($own);
        }
        // What the resource's own form keeps from the user stays out of the other form too.
        $names = array_map(fn (Field $field): string => $field->name(), array_filter($own, fn (Field $field): bool => $field->writesOn(self::operation($record))));

        return array_values(array_filter(
            $form->fields,
            fn (Field $field): bool => in_array($field->name(), $names, true) && $this->access->shows($resource, $field, $record),
        ));
    }

    /**
     * An update may leave a field out, which keeps its value.
     *
     * @param  Resource<*>  $resource
     * @return array<string, mixed>
     */
    public function validate(Request $request, Resource $resource, ?Model $record, ?Form $form = null): array
    {
        return $this->check($resource, $this->fields($resource, $record, $form), $request->all(), $record);
    }

    /**
     * The values that a write of the fields would store, from what a browser sent.
     *
     * @param  Resource<*>  $resource
     * @param  list<Field>  $seen  Those that the user sees.
     * @param  array<mixed>  $sent
     * @return array<string, mixed>
     */
    public function check(Resource $resource, array $seen, #[SensitiveParameter] array $sent, ?Model $record = null): array
    {
        $operation = self::operation($record);
        $fields = array_filter($seen, fn (Field $field): bool => $field->writesOn($operation));
        $names = array_map(fn (Field $field): string => $field->name(), $fields);
        $fields = array_combine($names, $fields);

        $stored = $record === null ? [] : $this->values->fields($record, $seen);
        /** @var array<string, mixed> $sent */
        $sent = array_intersect_key($sent, $fields);
        if ($record === null) {
            $sent += array_merge([], ...array_map(fn (Field $field): array => $field->defaults(), array_values($fields)));
        }
        foreach ($fields as $name => $field) {
            if (! array_key_exists($name, $sent) && array_intersect_key(array_flip($field->dependsOn()), $sent) !== []) {
                $sent[$name] = $stored[$name] ?? null;
            }
        }
        $sent = array_combine(array_keys($sent), array_map(fn (mixed $value, string $name): mixed => $fields[$name]->clean($value), $sent, array_keys($sent)));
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
                ...$field->rulesBeside($sent, $stored),
                ...($field instanceof ChoosesRecords && ($field->relatedRecords() !== null || $field instanceof MorphKey) ? [$this->related->rule($field, $record, $sent, $stored)] : []),
                ...($field->isUnique ? [$this->unique($resource, $name, $record)] : []),
            ];
        }
        /** @var array<string, mixed> $validated */
        $validated = $this->validator->make($sent, $rules, attributes: array_map(fn (Field $field): string => $field->attribute(), $fields))->validate();

        $values = [];
        foreach ($validated as $name => $value) {
            $field = $fields[$name];
            // Laravel's validator runs no rule on a text of spaces alone.
            $isBlank = $value === null || is_string($value) && trim($value) === '';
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
     * What names the values that the form starts with: a record's title, an option's label or an icon's drawing. A record
     * that the user can't list goes without a name.
     *
     * @param  list<Field>  $fields
     * @return Map<Map<list<IconElement>>|list<SelectOption>|string>
     */
    public function optionLabels(array $fields, ?Model $record): Map
    {
        $values = $record === null
            ? array_merge([], ...array_map(fn (Field $field): array => $field->defaults(), $fields))
            : $this->values->fields($record, $fields);

        return $this->labels($fields, $values);
    }

    /**
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return Map<Map<list<IconElement>>|list<SelectOption>|string>
     */
    public function labels(array $fields, array $values): Map
    {
        $labels = [];
        foreach ($fields as $field) {
            $value = $values[$field->name()] ?? null;
            $label = $field instanceof IconPicker ? IconDrawings::of($value) : $this->chosenLabel($field, $value, $values);
            if ($label !== null) {
                $labels[$field->name()] = $label;
            }
        }

        return new Map($labels);
    }

    /**
     * @param  array<string, mixed>  $values
     * @return list<SelectOption>|string|null
     */
    private function chosenLabel(Field $field, mixed $value, array $values): array|string|null
    {
        $keys = RelatedRecords::keys($value) ?? [];
        $offered = $field instanceof ChoosesRecords ? $field->relatedRecords(RelatedRecords::type($field, $values)) : null;
        $options = match (true) {
            $offered !== null => $this->related->chosen($offered, $keys),
            $field instanceof Select => $field->labelled($keys),
            default => [],
        };

        return match (true) {
            $options === [] => null,
            is_array($value) => $options,
            default => $options[0]->label,
        };
    }

    private static function operation(?Model $record): Operation
    {
        return $record === null ? Operation::Create : Operation::Edit;
    }
}
