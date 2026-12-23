<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Form\FieldStates;
use Halogen\Form\FormValues;
use Halogen\Form\Lookup;
use Halogen\Form\RuleKind;
use Halogen\Form\Select;
use Halogen\Form\SubmittedForm;
use Halogen\Form\TextInput;
use Halogen\PanelResources;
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
use Illuminate\Validation\Rules\Exists;
use Illuminate\Validation\Rules\Unique;
use Illuminate\Validation\ValidationException;

/**
 * The fields of a resource's form that the user sees, which are the only ones that a write reads.
 *
 * @internal
 */
final readonly class RecordForm
{
    public function __construct(
        private PanelResources $resources,
        private ResourceAccess $access,
        private Factory $validator,
        private RelatedRecords $related,
        private RecordValues $values,
        private TenantOwnership $tenant,
        private CurrentPassword $passwords,
    ) {}

    /**
     * @param  Resource<*>  $resource
     * @return list<Field>
     */
    public function fields(Resource $resource, ?Model $record): array
    {
        $fields = array_filter(
            $resource->resolveForm()->fields,
            fn (Field $field): bool => $this->access->shows($resource, $field, $record),
        );

        return array_values(array_map(fn (Field $field): Field => $this->access->edits($resource, $field, $record) ? $field : $field->disabled(), $fields));
    }

    /**
     * An update may leave a field out, which keeps its value.
     *
     * @param  Resource<*>  $resource
     * @return array<string, mixed>
     */
    public function validate(Request $request, Resource $resource, ?Model $record): array
    {
        return array_diff_key($this->validated($request, $resource, $record), array_flip($this->names($resource, fn (Field $field): bool => $this->isCurrentPassword($field))));
    }

    /**
     * What a live validation asks: whether the fields that it names are valid, or all of them. The current password isn't
     * checked, so that nobody tries passwords this way.
     *
     * @param  Resource<*>  $resource
     *
     * @throws ValidationException
     */
    public function check(Request $request, Resource $resource, ?Model $record): void
    {
        $only = $request->headers->get('Precognition-Validate-Only');
        $only = $only === null ? null : array_map(trim(...), explode(',', $only));
        try {
            $this->validated($request, $resource, $record, $only);
        } catch (ValidationException $invalid) {
            $errors = array_filter($invalid->errors(), fn (string $path): bool => self::covers($only, $path), ARRAY_FILTER_USE_KEY);
            if ($errors !== []) {
                throw ValidationException::withMessages($errors);
            }
        }
    }

    /**
     * Checks the current password that the form asks for, once all else is valid. It counts the try, which a rolled back
     * transaction would forget, so call it outside the write's.
     *
     * @param  Resource<*>  $resource
     *
     * @throws ValidationException
     */
    public function confirmPassword(Request $request, Resource $resource, ?Model $record): void
    {
        $asked = $this->names($resource, fn (Field $field): bool => $this->isCurrentPassword($field));
        foreach ($asked === [] ? [] : array_intersect_key($this->validated($request, $resource, $record), array_flip($asked)) as $name => $password) {
            if (is_string($password) && ! $this->passwords->isCurrent($password)) {
                $field = array_find($resource->resolveForm()->fields, fn (Field $field): bool => $field->name() === $name);

                throw ValidationException::withMessages([$name => $field?->messages()["{$name}.".RuleKind::CurrentPassword->value] ?? Catalog::current()->message('validation.current_password')]);
            }
        }
    }

    /**
     * The fields whose value no record holds.
     *
     * @param  Resource<*>  $resource
     * @return list<string>
     */
    public function inputs(Resource $resource): array
    {
        return $this->names($resource, fn (Field $field): bool => $field->isInput());
    }

    /**
     * The value that the browser holds as the model gives it, or null for one that the field refuses.
     *
     * @param  Resource<*>  $resource
     */
    public function read(Resource $resource, Field $field, mixed $value): mixed
    {
        $state = $field->receive($value);
        $rules = [...$field->rules(), ...($field instanceof Select && $field->isRelationship() ? [$this->related->rule($field, null)] : [])];
        if (blank($state) || $this->validator->make([$field->name() => $state], [$field->name() => ['bail', ...$rules]])->fails()) {
            return null;
        }
        if ($field->isWriteOnly() || $field->isInput()) {
            return $state;
        }

        return (new ($resource->model()))->forceFill([$field->name() => $field->store($state)])->getAttribute($field->name());
    }

    /**
     * A model's value as the form shows it.
     *
     * @param  Resource<*>  $resource
     */
    public function shown(Resource $resource, Field $field, mixed $value): mixed
    {
        if ($field->isWriteOnly() || $field->isInput()) {
            return $value;
        }

        return $this->values->encoded((new ($resource->model()))->forceFill([$field->name() => $value]), [$field])[$field->name()] ?? null;
    }

    /**
     * @param  Resource<*>  $resource
     * @param  list<string>|null  $only  The paths to check, or null for each.
     * @return array<string, mixed>
     */
    private function validated(Request $request, Resource $resource, ?Model $record, ?array $only = null): array
    {
        $operation = $record === null ? Operation::Create : Operation::Edit;
        $fields = array_filter($this->fields($resource, $record), fn (Field $field): bool => $field->writesOn($operation));
        $names = array_map(fn (Field $field): string => $field->name(), $fields);
        $fields = array_combine($names, $fields);

        $stored = $record === null ? [] : $this->values->fields($record, array_values($fields));
        /** @var array<string, mixed> $sent */
        $sent = $request->only($names);
        if ($record === null) {
            $sent += array_merge([], ...array_map(fn (Field $field): array => $field->defaults(), array_values($fields)));
        }
        $sent = array_combine(array_keys($sent), array_map(fn (mixed $value, string $name): mixed => $fields[$name]->receive($value), $sent, array_keys($sent)));
        $states = FieldStates::resolve(array_map(fn (Field $field): FieldBase => $field->base(), array_values($fields)), new FormValues($sent + $stored));
        if ($states->unsettled !== []) {
            throw ValidationException::withMessages(Arr::mapWithKeys($states->unsettled, fn (string $name): array => [
                $name => Catalog::current()->message('validation.unsettled', ['attribute' => $fields[$name]->attribute()]),
            ]));
        }
        $fields = array_diff_key($fields, array_flip($states->excluded));
        $sent = array_intersect_key($sent, $fields);
        $labels = array_map(fn (Field $field): string => $field->attribute(), $fields);
        $form = new SubmittedForm($sent, array_intersect_key($stored, $fields), $labels);

        $rules = [];
        foreach ($fields as $name => $field) {
            if (! self::reads($only, $name)) {
                continue;
            }
            $isRequired = $field->requiresOn($operation) || in_array($name, $states->required, true);
            $keepsValue = $record !== null && ! $this->isCurrentPassword($field) && ! (in_array($name, $states->required, true) && blank($stored[$name] ?? null));
            $rules[$name] = [
                'bail',
                ...($keepsValue ? ['sometimes'] : []),
                $isRequired ? 'required' : 'nullable',
                ...$field->rules(),
                ...$field->rulesBeside($form),
                ...($field instanceof Select && $field->isRelationship() ? [$this->related->rule($field, $record)] : []),
                ...array_map(fn (Lookup $lookup): Unique|Exists => $this->lookup($resource, $name, $lookup, $record), array_values($field->lookups)),
            ];
            $items = $field->itemRules($sent[$name] ?? null);
            if ($items !== []) {
                $rules["{$name}.*"] = ['bail', ...$items];
                $labels["{$name}.*"] = $labels[$name];
            }
        }
        $messages = array_merge([], ...array_map(fn (Field $field): array => $field->messages(), array_values($fields)));
        /** @var array<string, mixed> $validated */
        $validated = $this->validator->make($sent, $rules, $messages, $labels)->validate();

        $values = [];
        foreach ($validated as $name => $value) {
            $field = $fields[$name];
            // Laravel's validator runs no rule on a text of spaces alone.
            $isBlank = $value === null || is_string($value) && trim($value) === '';
            if (! $isBlank || ! $field->isWriteOnly()) {
                $values[$name] = $isBlank ? $field->blank() : $field->store($value);
            }
        }

        return $values;
    }

    /** @param Resource<*> $resource */
    private function lookup(Resource $resource, string $name, Lookup $lookup, ?Model $record): Unique|Exists
    {
        $model = $lookup->column?->model() ?? $resource->model();
        $column = $lookup->column?->name() ?? $name;
        $rule = $lookup->kind === RuleKind::Unique ? Rule::unique($model, $column) : Rule::exists($model, $column);
        $holder = $model === $resource->model() ? $resource : $this->resources->ofModel($model);
        if ($holder !== null && $this->tenant->keepsToTenant($holder)) {
            // A value that another tenant has is free, and the error would tell of it. A record in the trash still has its own.
            $owned = $this->tenant->scope($holder, (new $model)->newQueryWithoutScopes());
            $key = $owned->getModel()->getQualifiedKeyName();
            $rule->where(fn (Builder $query) => $query->whereIn($key, $owned->select($key)->toBase()));
        }
        if ($lookup->where !== null) {
            $rule->where($lookup->where);
        }

        return $rule instanceof Unique && $record instanceof $model ? $rule->ignore($record) : $rule;
    }

    /**
     * @param  Resource<*>  $resource
     * @param  callable(Field): bool  $matches
     * @return list<string>
     */
    private function names(Resource $resource, callable $matches): array
    {
        return array_map(fn (Field $field): string => $field->name(), array_values(array_filter($resource->resolveForm()->fields, $matches)));
    }

    private function isCurrentPassword(Field $field): bool
    {
        return $field instanceof TextInput && $field->isCurrentPassword;
    }

    /**
     * Whether the path is one of those, or under one.
     *
     * @param  list<string>|null  $only
     */
    private static function covers(?array $only, string $path): bool
    {
        return $only === null || array_any($only, fn (string $one): bool => $path === $one || str_starts_with($path, "{$one}."));
    }

    /**
     * Whether a path names the field or something in it.
     *
     * @param  list<string>|null  $only
     */
    private static function reads(?array $only, string $name): bool
    {
        return self::covers($only, $name) || array_any($only ?? [], fn (string $one): bool => str_starts_with($one, "{$name}."));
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
            if ($field instanceof Select && $field->isRelationship() && $record !== null) {
                $labels[$field->name()] = $this->related->title($field, $record);
            }
        }

        return new Map(array_filter($labels, fn (?string $label): bool => $label !== null));
    }
}
