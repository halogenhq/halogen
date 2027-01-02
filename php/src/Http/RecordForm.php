<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Accounts\PasswordConfirmation;
use Halogen\Accounts\PasswordConfirmationRequired;
use Halogen\Action\BoundAction;
use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Files\FileSaves;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Condition;
use Halogen\Form\Field;
use Halogen\Form\FieldStates;
use Halogen\Form\FieldValue;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\FormLevel;
use Halogen\Form\FormState;
use Halogen\Form\FormTree;
use Halogen\Form\FormValues;
use Halogen\Form\IconPicker;
use Halogen\Form\ItemForm;
use Halogen\Form\Layout;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Form\RuleKind;
use Halogen\Form\SaveButton;
use Halogen\Form\Select;
use Halogen\Form\Step;
use Halogen\Form\SubmittedForm;
use Halogen\Form\TextInput;
use Halogen\I18n\Translations;
use Halogen\Icons\IconDrawings;
use Halogen\Resource;
use Halogen\Schema\FieldBase;
use Halogen\Schema\IconElement;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\SelectOption;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Exceptions\HttpResponseException;
use Illuminate\Http\Request;
use Illuminate\Validation\Rule;
use Illuminate\Validation\ValidationException;
use SensitiveParameter;

/**
 * The fields of a resource's form that the user sees, which are the only ones that a write reads.
 *
 * @internal
 */
#[Scoped]
final readonly class RecordForm
{
    public function __construct(
        private FormAccess $access,
        private FormRules $rules,
        private PanelValidator $validator,
        private RelatedRecords $related,
        private RecordValues $values,
        private CurrentPassword $passwords,
        private FileSaves $files,
        private PasswordConfirmation $confirmation,
    ) {}

    /**
     * @param  Resource<*>  $resource
     * @param  ?Form  $form  A form of some of the resource's fields, in place of its own.
     * @param  list<string>  $imported  The fields that an import writes, which a page may only show.
     * @return list<Field>
     */
    public function fields(Resource $resource, ?Model $record, ?Form $form = null, array $imported = []): array
    {
        $fields = array_map(fn (Field $field): Field => in_array($field->name(), $imported, true) ? $field->open() : $field, $resource->newForm()->fields);
        $own = $this->access->seen($resource, $fields, $record);
        if ($record !== null && $this->isDisabled($resource, $record)) {
            array_map(fn (Field $field): Field => $field->lock(), $own);
        }
        if ($form === null) {
            return $own;
        }
        // What the resource's own form keeps from the user stays out of the other form too.
        $names = self::names(array_filter($own, fn (Field $field): bool => $field->writesOn(self::operation($record))));

        return $this->access->seen($resource, array_filter($form->fields, fn (Field $field): bool => in_array($field->name(), $names, true)), $record);
    }

    /**
     * Whether nobody may save the record.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function isLocked(Resource $resource, Model $record): bool
    {
        return $resource->formLocked($record) !== null || $this->isDisabled($resource, $record);
    }

    /** @param Resource<*> $resource */
    private function isDisabled(Resource $resource, Model $record): bool
    {
        $form = $resource->resolveForm();
        if ($form->disabledWhen === null) {
            return false;
        }
        $read = Condition::fields($form->disabledWhen);
        $fields = array_values(array_filter($form->fields, fn (Field $field): bool => in_array($field->name(), $read, true) && ! $field->isInput() && ! $field->isWriteOnly()));

        return Condition::holds($form->disabledWhen, new FormValues($this->values->fields($record, $fields) + $record->attributesToArray()));
    }

    /**
     * The create form's fields, which start with the values that the page's URL holds. It fills what the user may write,
     * as the user would, and never a password, a file, an input that no record holds or a related record.
     *
     * @param  Resource<*>  $resource
     * @return list<Field>
     */
    public function starting(Resource $resource, mixed $fill): array
    {
        return array_map(fn (Field $field): Field => is_array($fill) && array_key_exists($field->name(), $fill) && $field->writesOn(Operation::Create)
            && ! $field->isInput() && $field->related === null && ! $field->isWriteOnly() && ! $field instanceof ListField && ! $field instanceof FileUpload
            ? $field->startingWith($fill[$field->name()])
            : $field, $this->fields($resource, null));
    }

    /**
     * An update may leave a field out, which keeps its value.
     *
     * @template TModel of Model
     *
     * @param  array<mixed>  $sent
     * @param  \Halogen\Resource<TModel>  $resource
     * @param  TModel|null  $record
     * @param  list<string>  $imported
     * @param  SentForm|null  $as  What a page or a modal sends, or null for the values of a program, a cell or an import.
     * @param  SaveButton|null  $button  The one that sent the form.
     * @return array<string, mixed>
     */
    public function validate(array $sent, Resource $resource, ?Model $record, ?Form $form = null, array $imported = [], ?SentForm $as = null, ?SaveButton $button = null): array
    {
        $seen = $this->fields($resource, $record, $form, $imported);
        $this->confirmInstead($resource, ($form ?? $resource->resolveForm())->fields, $seen, $sent, $record, button: $button);

        return array_diff_key($this->validated($resource, $seen, $sent, $record, as: $as, button: $button, withheld: $this->withheld($resource, $record, $seen, $as)), self::passwords([...$resource->resolveForm()->fields, ...$seen]));
    }

    /**
     * Checks what a request submits before the write starts, or answers a live validation.
     *
     * @param  \Halogen\Resource<Model>  $resource
     *
     * @throws ValidationException
     */
    public function submit(Request $request, Resource $resource, ?Model $record, ?Form $form = null, ?SaveButton $button = null): void
    {
        $seen = $this->fields($resource, $record, $form);
        $as = self::sentAs($request);
        if ($request->isAttemptingPrecognition()) {
            $this->check($request, $resource, $seen, $request->request->all(), ($form ?? $resource->resolveForm())->layouts(), $record, as: $as, button: $button);

            return;
        }
        $this->confirmInstead($resource, ($form ?? $resource->resolveForm())->fields, $seen, $request->request->all(), $record, button: $button);
        $asked = self::passwords([...$resource->resolveForm()->fields, ...$seen]);
        if ($asked !== []) {
            $this->confirm($asked, $this->validated($resource, $seen, $request->request->all(), $record, as: $as, button: $button, withheld: $this->withheld($resource, $record, $seen, $as)));
        }
    }

    public static function sentAs(Request $request): SentForm
    {
        return $request->query->getBoolean('_section') ? SentForm::Section : SentForm::Whole;
    }

    /**
     * What an action takes of its modal, once the current password that it may ask for is right. That's in none of the values.
     *
     * @param  Resource<*>  $resource
     * @param  list<Field>  $seen  Those that the user sees.
     * @param  array<mixed>  $sent
     * @param  array<string, mixed>|null  $stored  What a page's form started with, or null for one that starts from its defaults.
     * @param  BoundAction|null  $action  The one whose modal the fields are of.
     * @param  bool  $isConfirmed  Whether another request asked for the password.
     * @return array<string, mixed>
     *
     * @throws ValidationException
     * @throws PasswordConfirmationRequired
     */
    public function input(Resource $resource, array $seen, #[SensitiveParameter] array $sent, ?array $stored = null, ?BoundAction $action = null, bool $isConfirmed = false): array
    {
        $values = $this->validated($resource, $seen, $sent, null, stored: $stored, action: $action, as: SentForm::Whole);
        if (! $isConfirmed) {
            $this->confirmInstead($resource, $action === null ? $resource->resolveForm()->fields : $action->fields, $seen, $sent, stored: $stored);
        }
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
    public function check(Request $request, Resource $resource, array $seen, #[SensitiveParameter] array $sent, array $layouts, ?Model $record = null, ?array $stored = null, ?BoundAction $action = null, SentForm $as = SentForm::Whole, ?SaveButton $button = null): void
    {
        $only = $request->headers->get('Precognition-Validate-Only');
        $only = $only === null ? null : array_map(trim(...), explode(',', $only));
        try {
            $this->validated($resource, $seen, $sent, $record, $only, $stored, $action, $as, $button, $this->withheld($resource, $record, $seen, $as));
        } catch (ValidationException $invalid) {
            $errors = array_filter($invalid->errors(), fn (string $path): bool => CheckedForm::covers($only, $path), ARRAY_FILTER_USE_KEY);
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
        $states = self::states($seen, $values);
        $shown = array_diff_key($fields, array_flip($states->excluded));
        foreach ($steps as $step) {
            $names = self::names($step->fields());
            if ($step->afterValidation === null || array_intersect($names, array_keys($shown)) === [] || array_diff($only, $names) !== [] || array_diff(array_intersect($names, array_keys($shown)), $only) !== []) {
                continue;
            }
            $state = new FormState($operation, $this, $resource, new FormLevel($fields, $values));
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
     * Asks for a confirmation where the values that the form saves require the current password of a user whom the panel
     * takes none of.
     *
     * @param  Resource<*>  $resource
     * @param  array<Field>  $declared
     * @param  list<Field>  $seen
     * @param  array<mixed>  $sent
     * @param  array<string, mixed>|null  $stored
     *
     * @throws PasswordConfirmationRequired
     */
    private function confirmInstead(Resource $resource, array $declared, array $seen, #[SensitiveParameter] array $sent, ?Model $record = null, ?array $stored = null, ?SaveButton $button = null): void
    {
        $confirmed = $this->access->confirmed($resource, $declared, $record);
        if ($confirmed === []) {
            return;
        }
        $isNew = $record === null && $stored === null;
        $operation = $isNew ? Operation::Create : Operation::Edit;
        $stored ??= $record === null ? [] : $this->values->fields($record, $seen);
        [$fields, $values] = $this->received($resource, [...$seen, ...$confirmed], array_diff_key($sent, array_flip(self::names($confirmed))), $record, $isNew, $stored, $button);
        $fields += array_combine(self::names($seen), $seen);
        $values = self::withLanguages($fields, $values, $stored) + $stored;
        if ($isNew) {
            $values += array_merge([], ...array_map(fn (Field $field): array => $field->defaults(), $seen));
        }
        $states = self::states($fields, $values);
        $isRequired = fn (Field $field): bool => $field->writesOn($operation) && ! in_array($field->name(), $states->excluded, true)
            && ($field->requiresOn($operation) || in_array($field->name(), $states->required, true));
        if ($states->unsettled !== [] || array_any($confirmed, $isRequired)) {
            $this->confirmation->check(request());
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
        if ($field->isTranslatable()) {
            return is_array($state) ? $state : null;
        }
        $rules = [...$field->validationRules(), ...$this->rules->choices($field, new SubmittedForm($values, [], []))];
        if (blank($state) || $this->validator->make([$field->name() => $state], [$field->name() => ['bail', ...$rules]])->fails()) {
            return null;
        }
        $input = $field->column->model();
        if (is_a($input, Input::class, true)) {
            return InputClass::held($input, $field->name(), $field->store($state));
        }
        if ($field->related !== null) {
            return RelatedFields::cast($field, $field->store($state))->getAttribute($field->name());
        }
        if ($field->isWriteOnly() || $field->isInput() || ! is_a($input, Model::class, true)) {
            return $state;
        }

        return $field->column->holder()->forceFill([$field->name() => $field->store($state)])->getAttribute($field->name());
    }

    /**
     * The record that an item of a list would save, without what is blank or invalid. Whether a choice is one of its
     * field's is left to the save.
     *
     * @param  array<string, mixed>  $values
     */
    public function unsaved(ItemForm $form, array $values): Model
    {
        /** @var Model $record */
        $record = new ($form->class);
        foreach ($form->fields as $field) {
            if ($field->isWriteOnly() || $field->isInput() || $field->related !== null || $field instanceof ListField) {
                continue;
            }
            $state = $field->receive($values[$field->name()] ?? null);
            if (! blank($state) && ! $this->validator->make([$field->name() => $state], [$field->name() => $field->validationRules()])->fails()) {
                $record->forceFill([$field->name() => $field->store($state)]);
            }
        }

        return $record;
    }

    /**
     * A model's value as the form shows it.
     *
     * @param  Resource<*>  $resource
     */
    public function shown(Resource $resource, Field $field, mixed $value): mixed
    {
        if ($field->isWriteOnly() || $field->isTranslatable()) {
            return $value;
        }
        $model = $field->column->model();
        if (is_a($model, Input::class, true)) {
            $blank = new ($resource->model());

            return $this->values->encode([$field], $this->values->hydrate($blank, [$field], [$field->name() => InputClass::wire($value)]))[$field->name()] ?? null;
        }
        if ($field->isInput() || ! is_a($model, Model::class, true)) {
            return $value;
        }
        if ($field->related !== null) {
            return $this->values->attributes(RelatedFields::cast($field, $value), [$field->name()])[$field->name()] ?? null;
        }

        return $this->values->encoded($field->column->holder()->forceFill([$field->name() => $value]), [$field])[$field->name()] ?? null;
    }

    /**
     * @template TModel of Model
     *
     * @param  \Halogen\Resource<TModel>  $resource
     * @param  TModel|null  $record
     * @param  list<Field>  $seen
     * @return list<string>
     */
    private function withheld(Resource $resource, ?Model $record, array $seen, ?SentForm $as): array
    {
        return $record === null || $as === null ? [] : $this->values->withheld($resource, $record, $seen);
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
     * @param  list<string>  $withheld  The fields that the page shows without the value that the record has.
     * @return array<string, mixed>
     */
    private function validated(Resource $resource, array $seen, #[SensitiveParameter] array $sent, ?Model $record, ?array $only = null, ?array $stored = null, ?BoundAction $action = null, ?SentForm $as = null, ?SaveButton $button = null, array $withheld = []): array
    {
        $isNew = $record === null && $stored === null;
        $holder = $record ?? ($stored === null ? null : NoRecord::holding($stored));
        $operation = $isNew ? Operation::Create : Operation::Edit;
        $stored ??= $record === null ? [] : $this->values->fields($record, $seen);
        [$fields, $received] = $this->received($resource, $seen, $sent, $record, $isNew, $stored, $button);
        $sent = self::withLanguages($fields, $received, $stored);
        $set = new RuleSet;
        $form = new CheckedForm($resource, $operation, $seen, $stored, $this->files->held($seen, $holder), $record, $only, $action, $as, $withheld);
        $submitted = $this->rules->add($set, $form, $fields, $sent);
        $this->validator->make($submitted, $set->rules, $set->messages, $set->labels)->validate();
        if ($only === null && ! $isNew) {
            $this->checkItemsLeftOut($form, $fields, $sent);
        }

        $values = [];
        // Laravel's own answer drops what no rule names, such as the type of a block.
        foreach (array_intersect_key($submitted, $set->rules) as $name => $value) {
            $field = $fields[$name];
            if (! $field->isWriteOnly() || ! $field->isLeftBlank($value)) {
                $values[$name] = $field->storeOrBlank($field->isTranslatable() && is_array($value) && is_array($received[$name] ?? null) ? array_intersect_key($value, $received[$name]) : $value);
            }
        }

        return $values;
    }

    /**
     * Refuses a change of the form that takes the choice of an item it doesn't send out of its select's options.
     *
     * @param  array<string, Field>  $fields
     * @param  array<string, mixed>  $sent
     *
     * @throws ValidationException
     */
    private function checkItemsLeftOut(CheckedForm $form, array $fields, array $sent): void
    {
        $stored = array_intersect_key($form->stored, array_diff_key($fields, $sent));
        $lists = array_values(array_filter($fields, fn (Field $field): bool => $field instanceof ListField && isset($stored[$field->name()])));
        $paths = [];
        foreach (FormTree::values($lists, $stored) as $at) {
            if ($at->field instanceof Select && array_any($at->field->parentsOfOptions(), fn (string $name): bool => str_starts_with($name, FieldValue::OUTER))) {
                $paths[] = $at->path;
            }
        }
        if ($paths === []) {
            return;
        }
        $set = new RuleSet;
        $values = $this->rules->add($set, new CheckedForm($form->resource, $form->operation, array_values($fields), $form->stored, $form->files, $form->record, $paths, $form->action), $fields, $sent + $stored);
        $this->validator->make($values, array_intersect_key($set->rules, array_flip($paths)), $set->messages, $set->labels)->validate();
    }

    /**
     * The fields that a write takes, and their values once each field has read its own and the button has set its own.
     *
     * @param  Resource<*>  $resource
     * @param  list<Field>  $seen
     * @param  array<mixed>  $sent
     * @param  array<string, mixed>  $stored
     * @return array{array<string, Field>, array<string, mixed>}
     *
     * @throws AuthorizationException Where the page offers no such button.
     */
    private function received(Resource $resource, array $seen, #[SensitiveParameter] array $sent, ?Model $record, bool $isNew, array $stored, ?SaveButton $button): array
    {
        $fields = FormRules::writable($seen, $isNew ? Operation::Create : Operation::Edit, $resource->resolveForm()->fields);
        /** @var array<string, mixed> $sent */
        $sent = array_intersect_key($sent, $fields);
        if ($isNew) {
            // A new record's related one is created too, whatever the browser leaves out of it.
            $sent = array_filter($sent, fn (mixed $value, string $name): bool => $value !== null || ! $fields[$name] instanceof RelatedRecord, ARRAY_FILTER_USE_BOTH);
            $sent += array_merge([], ...array_map(fn (Field $field): array => $field->defaults(), array_values($fields)));
        }
        foreach ($fields as $name => $field) {
            if (! array_key_exists($name, $sent) && array_intersect_key(array_flip($field->dependsOn()), $sent) !== []) {
                $sent[$name] = $stored[$name] ?? null;
            }
        }
        $sent = array_combine(array_keys($sent), array_map(fn (mixed $value, string $name): mixed => $fields[$name]->receive($value), $sent, array_keys($sent)));

        return $button === null ? [$fields, $sent] : $this->press($button, $resource, $record, $fields, $sent, $stored);
    }

    /**
     * A language that the browser leaves out keeps its value, which the rules read.
     *
     * @param  array<string, Field>  $fields
     * @param  array<string, mixed>  $sent
     * @param  array<string, mixed>  $stored
     * @return array<string, mixed>
     */
    private static function withLanguages(array $fields, array $sent, array $stored): array
    {
        foreach ($fields as $name => $field) {
            if ($field->isTranslatable() && is_array($sent[$name] ?? null) && is_array($stored[$name] ?? null)) {
                $sent[$name] += $stored[$name];
            }
        }

        return $sent;
    }

    /**
     * The form with what the button sets in place. A field that these values disable still saves what the user gave it while
     * it was open.
     *
     * @param  Resource<*>  $resource
     * @param  array<string, Field>  $fields  Those that the write takes.
     * @param  array<string, mixed>  $sent
     * @param  array<string, mixed>  $stored
     * @return array{array<string, Field>, array<string, mixed>}
     *
     * @throws AuthorizationException Where the page offers no such button.
     */
    private function press(SaveButton $button, Resource $resource, ?Model $record, array $fields, array $sent, array $stored): array
    {
        $set = Form::set($button, $fields);
        $closed = self::states($fields, $sent + $stored)->excluded;
        if ($set === null || ! $this->access->offers($resource, $button, $record) || ! $button->showsOn(self::operation($record), self::formValues($fields, $sent + $stored)->without($closed))) {
            throw new AuthorizationException;
        }
        $fields = array_map(fn (Field $field): Field => in_array($field->name(), $closed, true) ? $field : $field->enabled(), $fields);
        foreach ($button->values($set) as $name => $value) {
            $fields[$name] = $set[$name];
            $sent[$name] = $set[$name]->receive($value);
        }
        if (array_intersect($button->names(), self::states($fields, $sent + $stored)->excluded) !== []) {
            throw new AuthorizationException;
        }

        return [$fields, $sent];
    }

    /**
     * @param  array<Field>  $fields
     * @param  array<string, mixed>  $values
     */
    private static function states(array $fields, array $values): FieldStates
    {
        return FieldStates::resolve(array_map(fn (Field $field): FieldBase => $field->base(), array_values($fields)), self::formValues($fields, $values));
    }

    /**
     * @param  array<Field>  $fields
     * @param  array<string, mixed>  $values
     */
    private static function formValues(array $fields, array $values): FormValues
    {
        return new FormValues($values, self::names(array_filter($fields, fn (Field $field): bool => $field->isTranslatable())), Translations::current()->first());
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
     * What names the values that the form starts with: a record's title, an option's label or an icon's drawing. A record
     * that the user can't list goes without a name.
     *
     * @param  list<Field>  $fields
     * @return Map<Map<list<IconElement>>|list<SelectOption>|string>
     */
    public function optionLabels(array $fields, ?Model $record, Operation $operation): Map
    {
        $values = $record === null ? FormTree::starts($fields, $operation) : $this->values->fields($record, $fields);

        return $this->labels($fields, $values, $operation);
    }

    /**
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return Map<Map<list<IconElement>>|list<SelectOption>|string>
     */
    public function labels(array $fields, array $values, Operation $operation): Map
    {
        $labels = $chosen = [];
        $added = $operation === Operation::View ? [] : FormTree::added($fields, $values, $operation);
        foreach ([...FormTree::values($fields, $values, shownOn: $operation), ...$added] as $at) {
            $isOfItem = $at->path !== $at->field->name();
            $drawings = $at->field instanceof IconPicker ? IconDrawings::of($at->value) : null;
            if ($drawings !== null) {
                $held = $labels[$at->place] ?? null;
                $labels[$at->place] = $held instanceof Map ? new Map([...$held->entries, ...$drawings->entries]) : $drawings;
            } elseif ($isOfItem) {
                // The items' choices are one field's, so the server looks them up at once.
                $chosen[$at->place] = [$at->field, [...$chosen[$at->place][1] ?? [], ...RelatedRecords::keys($at->value) ?? []]];
            } elseif (($options = $this->chosen($at->field, RelatedRecords::keys($at->value) ?? [], $values)) !== []) {
                $labels[$at->place] = is_array($at->value) ? $options : $options[0]->label;
            }
        }
        foreach ($chosen as $place => [$field, $keys]) {
            $options = $this->chosen($field, array_values(array_unique($keys)), []);
            if ($options !== []) {
                $labels[$place] = $options;
            }
        }

        return new Map($labels);
    }

    /**
     * @param  list<string>  $keys
     * @param  array<string, mixed>  $values
     * @return list<SelectOption>
     */
    private function chosen(Field $field, array $keys, array $values): array
    {
        $offered = $field instanceof ChoosesRecords ? $field->relatedRecords(RelatedRecords::type($field, $values)) : null;

        return match (true) {
            $offered !== null => $this->related->chosen($offered, $keys),
            $field instanceof Select => $field->labelled($keys),
            default => [],
        };
    }

    private static function operation(?Model $record): Operation
    {
        return $record === null ? Operation::Create : Operation::Edit;
    }
}
