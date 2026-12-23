<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Files\FileSaves;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\FieldStates;
use Halogen\Form\FileUpload;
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
use SensitiveParameter;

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
        private FileSaves $files,
    ) {}

    /**
     * @param  Resource<*>  $resource
     * @param  ?Form  $form  A form of some of the resource's fields, in place of its own.
     * @param  list<string>  $imported  The fields that an import writes, which a page may only show.
     * @return list<Field>
     */
    public function fields(Resource $resource, ?Model $record, ?Form $form = null, array $imported = []): array
    {
        $own = array_filter($resource->resolveForm()->fields, fn (Field $field): bool => $this->access->shows($resource, $field, $record));
        $own = array_values(array_map(fn (Field $field): Field => $this->locked($resource, in_array($field->name(), $imported, true) ? $field->open() : $field, $record), $own));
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
     * @param  list<string>  $imported
     * @return array<string, mixed>
     */
    public function validate(Request $request, Resource $resource, ?Model $record, ?Form $form = null, array $imported = []): array
    {
        $seen = $this->fields($resource, $record, $form, $imported);

        return array_diff_key($this->validated($resource, $seen, $request->all(), $record), self::passwords([...$resource->resolveForm()->fields, ...$seen]));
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
        $seen = $this->fields($resource, $record, $form);
        if ($request->isAttemptingPrecognition()) {
            $this->check($request, $resource, $seen, $request->all(), ($form ?? $resource->resolveForm())->layouts(), $record);

            return;
        }
        $asked = self::passwords([...$resource->resolveForm()->fields, ...$seen]);
        if ($asked !== []) {
            $this->confirm($asked, $this->validated($resource, $seen, $request->all(), $record));
        }
    }

    /**
     * What an action takes of its modal, once the current password that it may ask for is right. That's in none of the values.
     *
     * @param  Resource<*>  $resource
     * @param  list<Field>  $seen  Those that the user sees.
     * @param  array<mixed>  $sent
     * @param  array<string, mixed>|null  $stored  What a page's form started with, or null for one that starts from its defaults.
     * @param  BoundAction|null  $action  The one whose modal the fields are of.
     * @return array<string, mixed>
     *
     * @throws ValidationException
     */
    public function input(Resource $resource, array $seen, #[SensitiveParameter] array $sent, ?array $stored = null, ?BoundAction $action = null): array
    {
        $values = $this->validated($resource, $seen, $sent, null, stored: $stored, action: $action);
        $asked = self::passwords($seen);
        $this->confirm($asked, $values);

        return array_diff_key($values, $asked);
    }

    /**
     * What a live validation asks: whether the fields that it names are valid, or all of them. The current password isn't
     * checked, so that nobody tries passwords this way.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $seen
     * @param  array<mixed>  $sent
     * @param  list<Layout>  $layouts  Those of the form, whose steps a wizard passes one by one.
     * @param  array<string, mixed>|null  $stored  What a page's form started with.
     *
     * @throws ValidationException
     */
    public function check(Request $request, Resource $resource, array $seen, #[SensitiveParameter] array $sent, array $layouts, ?Model $record = null, ?array $stored = null, ?BoundAction $action = null): void
    {
        $only = $request->headers->get('Precognition-Validate-Only');
        $only = $only === null ? null : array_map(trim(...), explode(',', $only));
        try {
            $this->validated($resource, $seen, $sent, $record, $only, $stored, $action);
        } catch (ValidationException $invalid) {
            $errors = array_filter($invalid->errors(), fn (string $path): bool => self::covers($only, $path), ARRAY_FILTER_USE_KEY);
            if ($errors !== []) {
                throw ValidationException::withMessages($errors);
            }
        }
        if ($only !== null) {
            $this->passStep($resource, $seen, $sent, array_filter($layouts, fn (Layout $layout): bool => $layout instanceof Step), $record === null && $stored === null ? Operation::Create : Operation::Edit, $only);
        }
    }

    /**
     * Runs the `afterValidation()` of the wizard's step whose fields a live validation names. The page takes what it sets
     * before the next step opens.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $seen
     * @param  array<mixed>  $sent
     * @param  array<Step>  $steps
     * @param  list<string>  $only
     */
    private function passStep(Resource $resource, array $seen, #[SensitiveParameter] array $sent, array $steps, Operation $operation, array $only): void
    {
        $seen = array_values(array_filter($seen, fn (Field $field): bool => $field->showsOn($operation)));
        $fields = array_combine(self::names($seen), $seen);
        /** @var array<string, mixed> $values */
        $values = array_intersect_key($sent, $fields);
        $states = FieldStates::resolve(array_map(fn (Field $field): FieldBase => $field->base(), $seen), new FormValues($values));
        $shown = array_diff_key($fields, array_flip($states->excluded));
        foreach ($steps as $step) {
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
     * @param  array<string, Field>  $asked
     * @param  array<string, mixed>  $values
     *
     * @throws ValidationException
     */
    private function confirm(array $asked, #[SensitiveParameter] array $values): void
    {
        foreach (array_intersect_key($values, $asked) as $name => $password) {
            if (is_string($password) && ! $this->passwords->isCurrent($password)) {
                throw ValidationException::withMessages([$name => $asked[$name]->messages()["{$name}.".RuleKind::CurrentPassword->value] ?? Catalog::current()->message('validation.current_password')]);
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
        $input = $field->column->model();
        if (is_a($input, Input::class, true)) {
            return InputClass::held($input, $field->name(), $field->store($state));
        }
        if ($field->isWriteOnly() || $field->isInput()) {
            return $state;
        }

        return $field->column->holder()->forceFill([$field->name() => $field->store($state)])->getAttribute($field->name());
    }

    /**
     * A model's value as the form shows it.
     *
     * @param  Resource<*>  $resource
     */
    public function shown(Resource $resource, Field $field, mixed $value): mixed
    {
        if ($field->isWriteOnly()) {
            return $value;
        }
        if (is_a($field->column->model(), Input::class, true)) {
            $blank = new ($resource->model());

            return $this->values->encode([$field], $this->values->hydrate($blank, [$field], [$field->name() => InputClass::wire($value)]))[$field->name()] ?? null;
        }
        if ($field->isInput()) {
            return $value;
        }

        return $this->values->encoded($field->column->holder()->forceFill([$field->name() => $value]), [$field])[$field->name()] ?? null;
    }

    /**
     * The values that a write of the fields would store, from what a browser sent.
     *
     * @param  Resource<*>  $resource
     * @param  list<Field>  $seen  Those that the user sees.
     * @param  array<mixed>  $sent
     * @param  list<string>|null  $only  The paths to check, or null for each.
     * @param  array<string, mixed>|null  $stored  The values that the fields have, where no record holds them.
     * @param  BoundAction|null  $action  The one whose modal the fields are of.
     * @return array<string, mixed>
     */
    private function validated(Resource $resource, array $seen, #[SensitiveParameter] array $sent, ?Model $record, ?array $only = null, ?array $stored = null, ?BoundAction $action = null): array
    {
        $isNew = $record === null && $stored === null;
        $holder = $record ?? ($stored === null ? null : NoRecord::holding($stored));
        $operation = $isNew ? Operation::Create : Operation::Edit;
        // The server alone writes the names of a file field's uploads.
        $names = array_map(fn (Field $field): ?string => $field instanceof FileUpload ? $field->names?->name() : null, [...$resource->resolveForm()->fields, ...$seen]);
        $fields = array_filter($seen, fn (Field $field): bool => $field->writesOn($operation) && ! in_array($field->name(), $names, true));
        $names = array_map(fn (Field $field): string => $field->name(), $fields);
        $fields = array_combine($names, $fields);

        $stored ??= $record === null ? [] : $this->values->fields($record, $seen);
        /** @var array<string, mixed> $sent */
        $sent = array_intersect_key($sent, $fields);
        if ($isNew) {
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
            $keepsValue = ! $isNew && ! self::isCurrentPassword($field) && ! (in_array($name, $states->required, true) && blank($stored[$name] ?? null));
            $rules[$name] = [
                'bail',
                ...($keepsValue ? ['sometimes'] : []),
                $isRequired ? 'required' : 'nullable',
                ...$field->rules(),
                ...$this->choiceRules($field, $record, $submitted),
                ...($field instanceof FileUpload ? [$this->fileRule($resource, $field, $holder, $action)] : []),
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
    private function fileRule(Resource $resource, FileUpload $field, ?Model $record, ?BoundAction $action): Closure
    {
        return function (string $attribute, mixed $value, Closure $fail) use ($resource, $field, $record, $action): void {
            $problem = $this->files->problem($resource, $field, $value, $record, $action);
            if ($problem !== null) {
                $fail($problem);
            }
        };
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
     * The field as the user has it: read-only where the policy lets them see it alone.
     *
     * @param  Resource<*>  $resource
     */
    private function locked(Resource $resource, Field $field, ?Model $record): Field
    {
        return $this->access->edits($resource, $field, $record) ? $field : $field->lock();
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
     * The fields that take the current password, by name.
     *
     * @param  array<Field>  $fields
     * @return array<string, Field>
     */
    private static function passwords(array $fields): array
    {
        $asked = array_filter($fields, self::isCurrentPassword(...));

        return array_combine(self::names($asked), $asked);
    }

    /**
     * @param  array<Field>  $fields
     * @return list<string>
     */
    private static function names(array $fields): array
    {
        return array_values(array_map(fn (Field $field): string => $field->name(), $fields));
    }

    public static function isCurrentPassword(Field $field): bool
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
