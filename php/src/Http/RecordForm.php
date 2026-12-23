<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\FieldStates;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\FormValues;
use Halogen\Form\IconPicker;
use Halogen\Form\Layout;
use Halogen\Form\Lookup;
use Halogen\Form\MorphKey;
use Halogen\Form\RuleKind;
use Halogen\Form\Select;
use Halogen\Form\Step;
use Halogen\Form\SubmittedForm;
use Halogen\Form\TextInput;
use Halogen\Icons\IconDrawings;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\FieldBase;
use Halogen\Schema\IconElement;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\SelectOption;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder;
use Illuminate\Http\Exceptions\HttpResponseException;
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
        private PanelValidator $validator,
        private RelatedRecords $related,
        private RecordValues $values,
        private TenantOwnership $tenant,
        private CurrentPassword $passwords,
    ) {}

    /**
     * @param  Resource<*>  $resource
     * @param  ?Form  $form  A form of some of the resource's fields, in place of its own.
     * @return list<Field>
     */
    public function fields(Resource $resource, ?Model $record, ?Form $form = null): array
    {
        $own = array_filter($resource->resolveForm()->fields, fn (Field $field): bool => $this->access->shows($resource, $field, $record));
        $own = array_values(array_map(fn (Field $field): Field => $this->locked($resource, $field, $record), $own));
        if ($form === null) {
            return $own;
        }
        // What the resource's own form keeps from the user stays out of the other form too.
        $names = self::names(array_filter($own, fn (Field $field): bool => $field->writesOn(self::operation($record))));
        $fields = array_filter($form->fields, fn (Field $field): bool => in_array($field->name(), $names, true) && $this->access->shows($resource, $field, $record));

        return array_values(array_map(fn (Field $field): Field => $this->locked($resource, $field, $record), $fields));
    }

    /**
     * An update may leave a field out, which keeps its value.
     *
     * @param  Resource<*>  $resource
     * @return array<string, mixed>
     */
    public function validate(Request $request, Resource $resource, ?Model $record, ?Form $form = null): array
    {
        return array_diff_key($this->validated($request, $resource, $record, $form), array_flip($this->currentPasswords($resource, $form)));
    }

    /**
     * Checks what a request submits before the write starts, or answers a live validation.
     *
     * @param  \Halogen\Resource<Model>  $resource
     *
     * @throws ValidationException
     */
    public function submit(Request $request, Resource $resource, ?Model $record, ?Form $form = null): void
    {
        if ($request->isAttemptingPrecognition()) {
            $this->check($request, $resource, $record, $form);
        } else {
            $this->confirmPassword($request, $resource, $record, $form);
        }
    }

    /**
     * What a live validation asks: whether the fields that it names are valid, or all of them. The current password isn't
     * checked, so that nobody tries passwords this way.
     *
     * @param  \Halogen\Resource<Model>  $resource
     *
     * @throws ValidationException
     */
    private function check(Request $request, Resource $resource, ?Model $record, ?Form $form): void
    {
        $only = $request->headers->get('Precognition-Validate-Only');
        $only = $only === null ? null : array_map(trim(...), explode(',', $only));
        try {
            $this->validated($request, $resource, $record, $form, $only);
        } catch (ValidationException $invalid) {
            $errors = array_filter($invalid->errors(), fn (string $path): bool => self::covers($only, $path), ARRAY_FILTER_USE_KEY);
            if ($errors !== []) {
                throw ValidationException::withMessages($errors);
            }
        }
        if ($only !== null) {
            $this->passStep($request, $resource, $record, $form, $only);
        }
    }

    /**
     * Runs the `afterValidation()` of the wizard's step whose fields a live validation names. The page takes what it sets
     * before the next step opens.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $only
     */
    private function passStep(Request $request, Resource $resource, ?Model $record, ?Form $form, array $only): void
    {
        $operation = self::operation($record);
        $seen = array_values(array_filter($this->fields($resource, $record, $form), fn (Field $field): bool => $field->showsOn($operation)));
        $fields = array_combine(self::names($seen), $seen);
        /** @var array<string, mixed> $values */
        $values = $request->only(array_keys($fields));
        $states = FieldStates::resolve(array_map(fn (Field $field): FieldBase => $field->base(), $seen), new FormValues($values));
        $shown = array_diff_key($fields, array_flip($states->excluded));
        foreach (array_filter(($form ?? $resource->resolveForm())->layouts(), fn (Layout $layout): bool => $layout instanceof Step) as $step) {
            $names = self::names($step->fields());
            if ($step->afterValidation === null || array_intersect($names, array_keys($shown)) === [] || array_diff($only, $names) !== [] || array_diff(array_intersect($names, array_keys($shown)), $only) !== []) {
                continue;
            }
            $state = new FormState($operation, $this, $resource, $fields, $values);
            ($step->afterValidation)($state);

            // A 204 has no body.
            throw new HttpResponseException(response()->noContent(headers: [
                'Precognition-Success' => 'true',
                'Halogen-Form-State' => rawurlencode((string) json_encode($state->patch(), JSON_THROW_ON_ERROR)),
            ]));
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
    private function confirmPassword(Request $request, Resource $resource, ?Model $record, ?Form $form): void
    {
        $asked = $this->currentPasswords($resource, $form);
        foreach ($asked === [] ? [] : array_intersect_key($this->validated($request, $resource, $record, $form), array_flip($asked)) as $name => $password) {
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
        return self::names(array_filter($resource->resolveForm()->fields, fn (Field $field): bool => $field->isInput()));
    }

    /**
     * The value that the browser holds as the model gives it, or null for one that the field refuses.
     *
     * @param  Resource<*>  $resource
     * @param  array<string, mixed>  $values  What the browser holds of the form.
     */
    public function read(Resource $resource, Field $field, mixed $value, array $values): mixed
    {
        $state = $field->receive($value);
        $rules = [...$field->rules(), ...$this->choiceRules($field, null, new SubmittedForm($values, [], []))];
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
    private function validated(Request $request, Resource $resource, ?Model $record, ?Form $form = null, ?array $only = null): array
    {
        $operation = self::operation($record);
        $seen = $this->fields($resource, $record, $form);
        $fields = array_filter($seen, fn (Field $field): bool => $field->writesOn($operation));
        $names = array_map(fn (Field $field): string => $field->name(), $fields);
        $fields = array_combine($names, $fields);

        $stored = $record === null ? [] : $this->values->fields($record, $seen);
        /** @var array<string, mixed> $sent */
        $sent = $request->only($names);
        if ($record === null) {
            $sent += array_merge([], ...array_map(fn (Field $field): array => $field->defaults(), array_values($fields)));
        }
        foreach ($fields as $name => $field) {
            if (! array_key_exists($name, $sent) && array_intersect_key(array_flip($field->dependsOn()), $sent) !== []) {
                $sent[$name] = $stored[$name] ?? null;
            }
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
        $submitted = new SubmittedForm($sent, $stored, $labels);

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
                ...$this->choiceRules($field, $record, $submitted),
                ...$field->rulesBeside($submitted),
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
     * The field as the user has it: disabled where the policy lets them see it alone.
     *
     * @param  Resource<*>  $resource
     */
    private function locked(Resource $resource, Field $field, ?Model $record): Field
    {
        return $this->access->edits($resource, $field, $record) ? $field : $field->disabled();
    }

    /** @return list<Closure> */
    private function choiceRules(Field $field, ?Model $record, SubmittedForm $form): array
    {
        $isRelated = $field instanceof ChoosesRecords && ($field->relatedRecords() !== null || $field instanceof MorphKey);
        // A type that the field doesn't offer has its own refusal, which says it all.
        if ($field instanceof MorphKey && filled($type = $form->values->get($field->typeName))) {
            $isRelated = is_string($type) && $field->relatedRecords($type) !== null;
        }

        return [...$field->choiceRules($form), ...($isRelated ? [$this->related->rule($field, $record, $form)] : [])];
    }

    /**
     * The fields that take the current password, in the resource's own form or in the one that takes its place.
     *
     * @param  Resource<*>  $resource
     * @return list<string>
     */
    private function currentPasswords(Resource $resource, ?Form $form): array
    {
        return self::names(array_filter([...$resource->resolveForm()->fields, ...$form->fields ?? []], $this->isCurrentPassword(...)));
    }

    /**
     * @param  array<Field>  $fields
     * @return list<string>
     */
    private static function names(array $fields): array
    {
        return array_values(array_map(fn (Field $field): string => $field->name(), $fields));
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
