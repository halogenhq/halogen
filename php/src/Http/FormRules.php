<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Files\FileSaves;
use Halogen\Files\HoldsFiles;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\FieldStates;
use Halogen\Form\FileUpload;
use Halogen\Form\FormValues;
use Halogen\Form\KeyValue;
use Halogen\Form\ListField;
use Halogen\Form\Lookup;
use Halogen\Form\MorphKey;
use Halogen\Form\RuleKind;
use Halogen\Form\SubmittedForm;
use Halogen\I18n\Translations;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\FieldBase;
use Halogen\Schema\Operation;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Arr;
use Illuminate\Validation\Rule;
use Illuminate\Validation\Rules\Exists;
use Illuminate\Validation\Rules\Unique;
use Illuminate\Validation\ValidationException;

/**
 * The rules of a form's values, and of the values of each item in its lists.
 *
 * @internal
 */
#[Scoped]
final readonly class FormRules
{
    public function __construct(private PanelResources $resources, private RelatedRecords $related, private TenantOwnership $tenant, private FileSaves $files, private RelatedFields $relatedFields) {}

    /**
     * Those that a write takes. The server alone writes the names of a file field's uploads.
     *
     * @param  array<Field>  $fields
     * @param  list<Field>  $others  Those that the user doesn't see too.
     * @return array<string, Field>
     */
    public static function writable(array $fields, Operation $operation, array $others = []): array
    {
        $names = array_map(fn (Field $field): ?string => $field instanceof FileUpload ? $field->names?->name() : null, [...$others, ...$fields]);
        $fields = array_filter($fields, fn (Field $field): bool => $field->writesOn($operation) && ! in_array($field->name(), $names, true));

        return array_combine(array_map(fn (Field $field): string => $field->name(), $fields), $fields);
    }

    /**
     * Adds the rules of the form's values.
     *
     * @param  array<string, Field>  $fields  Those that the write takes.
     * @param  array<string, mixed>  $sent
     * @return array<string, mixed> What the form submits, once its conditions left out what they hide.
     *
     * @throws ValidationException
     */
    public function add(RuleSet $set, CheckedForm $form, array $fields, array $sent): array
    {
        $isStored = $form->operation === Operation::Edit;

        return $this->level($set, $form, $fields, $sent, $form->stored, $isStored ? [$form->stored] : [], '', '', $isStored, $form->record?->getKey(), null);
    }

    /** @return list<Closure> */
    public function choices(Field $field, SubmittedForm $form, ?Model $record = null): array
    {
        $isRelated = $field instanceof ChoosesRecords && ($field->relatedRecords() !== null || $field instanceof MorphKey);
        // A type that the field doesn't offer has its own refusal, which says it all.
        if ($field instanceof MorphKey && filled($type = $form->values->get($field->typeName))) {
            $isRelated = is_string($type) && $field->relatedRecords($type) !== null;
        }

        return [...$field->choiceRules($form), ...($isRelated ? [$this->related->rule($field, $record, $form)] : [])];
    }

    /**
     * @param  array<string, Field>  $fields
     * @param  array<string, mixed>  $sent
     * @param  array<string, mixed>  $stored  What the record of these values holds.
     * @param  list<array<string, mixed>>  $kept  The values whose choices these may keep: an item's are those of any of its list's.
     * @param  mixed  $key  The key of that record, whose own value is no other's.
     * @param  ?SubmittedForm  $around  The form that these are an item of.
     * @return array<string, mixed>
     */
    private function level(RuleSet $set, CheckedForm $form, array $fields, array $sent, array $stored, array $kept, string $path, string $place, bool $isStored, mixed $key, ?SubmittedForm $around): array
    {
        $sent = array_intersect_key($sent, $fields);
        foreach ($fields as $name => $field) {
            if ($field instanceof KeyValue && isset($sent[$name])) {
                $sent[$name] = $field->withHeld($sent[$name], $isStored ? [$stored] : $kept);
            }
        }
        $translations = Translations::current();
        $translatable = array_values(array_map(fn (Field $field): string => $field->name(), array_filter($fields, fn (Field $field): bool => $field->isTranslatable())));
        $states = FieldStates::resolve(array_map(fn (Field $field): FieldBase => $field->base(), array_values($fields)), new FormValues($sent + $stored, $translatable, $translations->first(), $around?->values));
        if ($states->unsettled !== []) {
            throw ValidationException::withMessages(Arr::mapWithKeys($states->unsettled, fn (string $name): array => [
                $path.$name => Catalog::current()->message('validation.unsettled', ['attribute' => $fields[$name]->attribute()]),
            ]));
        }
        $fields = array_diff_key($fields, array_flip($states->excluded));
        $sent = array_intersect_key($sent, $fields);
        $labels = array_map(fn (Field $field): string => $field->attribute(), $fields);
        $submitted = new SubmittedForm($sent, $stored, $labels, $kept, $translatable, $around, $fields);

        foreach ($fields as $name => $field) {
            $at = $path.$name;
            if (! $form->reads($at)) {
                continue;
            }
            $isRequired = $field->requiresOn($form->operation) || in_array($name, $states->required, true);
            $keepsValue = $isStored && ! ($form->isWhole && $isRequired) && ! RecordForm::isCurrentPassword($field) && ! (in_array($name, $states->required, true) && blank($stored[$name] ?? null));
            $set->labels[$at] = $labels[$name];
            foreach ($field->messages() as $rule => $message) {
                $set->messages[$path.$rule] = $message;
            }
            if ($field->isTranslatable()) {
                $set->rules[$at] = ['bail', ...($keepsValue ? ['sometimes'] : []), 'array'];
                $value = array_key_exists($name, $sent) ? $sent[$name] : ($keepsValue ? null : []);
                $needed = $field->neededLocales() ?: ($isRequired ? [$translations->first()] : []);
                foreach (is_array($value) || $needed !== [] && ! $keepsValue && $value === null ? $translations->names : [] as $locale => $language) {
                    if (! $form->reads("{$at}.{$locale}")) {
                        continue;
                    }
                    $set->labels["{$at}.{$locale}"] = "{$labels[$name]} ({$language})";
                    foreach ($field->messages() as $rule => $message) {
                        $set->messages["{$at}.{$locale}".substr($rule, strlen($name))] = $message;
                    }
                    $set->rules["{$at}.{$locale}"] = ['bail', in_array($locale, $needed, true) ? 'required' : 'nullable', ...$field->validationRules(), ...$field->rulesBeside($submitted)];
                }

                continue;
            }
            $set->rules[$at] = [
                'bail',
                ...($keepsValue ? ['sometimes'] : []),
                $isRequired ? 'required' : 'nullable',
                ...$field->validationRules(),
                ...$this->choices($field, $submitted, $form->record),
                ...($field instanceof HoldsFiles ? [$this->fileRule($form, $field, $place.$name)] : []),
                ...$field->rulesBeside($submitted),
                ...array_map(fn (Lookup $lookup): Unique|Exists => $this->lookup($form->resource, $field, $lookup, $key), array_values($field->lookups)),
                ...($field->related !== null && array_key_exists($name, $sent) ? [new RelatedValueRule($this->relatedFields, $form, $field)] : []),
            ];
            $items = $field->itemRules($sent[$name] ?? null);
            if ($items !== []) {
                $set->rules["{$at}.*"] = ['bail', ...$items];
                $set->labels["{$at}.*"] = $labels[$name];
            }
            if ($field instanceof ListField && is_array($sent[$name] ?? null)) {
                $sent[$name] = $field->withItems($this->items($set, $form, $field, $field->itemsIn($sent[$name]), $at, $place.$name, $submitted));
            }
        }

        return $sent;
    }

    /**
     * Each item passes the rules of its fields over its own values.
     *
     * @param  array<array-key, mixed>  $items
     * @return array<array-key, mixed>
     */
    private function items(RuleSet $set, CheckedForm $form, ListField $list, array $items, string $path, string $place, SubmittedForm $around): array
    {
        $invalid = $earlier = $updated = [];
        foreach ($items as $index => $item) {
            $itemForm = $list->itemForm($item);
            if ($itemForm === null || ! is_array($item)) {
                $invalid["{$path}.{$index}"] = Catalog::current()->message('validation.item', ['position' => is_int($index) ? $index + 1 : $index, 'attribute' => $list->attribute()]);

                continue;
            }
            $inner = $itemForm->schemaPath($place);
            $kept = $form->items[$inner] ?? [];
            // The one record of a relation is the same whatever key the browser names.
            $key = $itemForm->key === null ? null : ($itemForm->isOne ? $kept[0] ?? [] : $item)[$itemForm->key] ?? null;
            // A key that none of the record's own has is a new item's, and so is one that an earlier item has.
            $own = match (true) {
                $itemForm->isOne => $kept[0] ?? null,
                ! is_scalar($key), in_array((string) $key, $updated, true) => null,
                default => array_find($kept, fn (array $one): bool => is_scalar($one[$itemForm->key] ?? null) && (string) $one[$itemForm->key] === (string) $key),
            };
            if ($own !== null && is_scalar($key)) {
                $updated[] = (string) $key;
            }
            $at = $itemForm->path($path, $index);
            $fields = self::writable($itemForm->fields, $form->operation, $itemForm->form->fields);
            $values = $this->level($set, $form, $fields, $itemForm->values($item), $own ?? [], $kept, $at, $inner, $own !== null, $own === null ? null : $key, $around);
            $items[$index] = $itemForm->with($item, $values);
            foreach ($fields as $name => $field) {
                if (! $field->isDistinct || ! isset($set->rules[$at.$name])) {
                    continue;
                }
                $held = self::held($field->comparable($values[$name] ?? null));
                if (array_intersect($held, $earlier[$inner.$name] ?? []) !== []) {
                    $set->rules[$at.$name][] = $field->refuseRepeated(...);
                }
                $earlier[$inner.$name] = [...$earlier[$inner.$name] ?? [], ...$held];
            }
        }
        if ($invalid !== []) {
            $set->rules[$path][] = function (string $attribute, mixed $value, Closure $fail) use ($invalid): void {
                foreach ($invalid as $at => $message) {
                    $fail($at, $message);
                }
            };
        }

        return $items;
    }

    /** @return list<string> What no later item may have again: each value but a blank one and a false. */
    private static function held(mixed $value): array
    {
        return match (true) {
            is_array($value) => array_merge([], ...array_map(self::held(...), array_values($value))),
            $value === null, $value === false, is_string($value) && trim($value) === '' => [],
            default => [json_encode($value, JSON_THROW_ON_ERROR)],
        };
    }

    private function fileRule(CheckedForm $form, Field&HoldsFiles $field, string $place): Closure
    {
        return function (string $attribute, mixed $value, Closure $fail) use ($form, $field, $place): void {
            $problem = $this->files->problem($form->resource, $field, $place, $value, $form->files[$place] ?? [], $form->action, $form->record);
            if ($problem !== null) {
                $fail($problem);
            }
        };
    }

    /** @param Resource<*> $resource */
    private function lookup(Resource $resource, Field $field, Lookup $lookup, mixed $key): Unique|Exists
    {
        $own = $field->column->model();
        $own = ! $field->isInput() && is_a($own, Model::class, true) ? $own : $resource->model();
        $model = $lookup->column?->model() ?? $own;
        $column = $lookup->column?->name() ?? $field->name();
        $rule = $lookup->kind === RuleKind::Unique ? Rule::unique($model, $column) : Rule::exists($model, $column);
        $holder = $model === $resource->model() ? $resource : $this->resources->ofModel($model);
        if ($holder !== null && $this->tenant->keepsToTenant($holder)) {
            // A value that another tenant has is free, and the error would tell of it. A record in the trash still has its own.
            $owned = $this->tenant->scope($holder, (new $model)->newQueryWithoutScopes());
            $name = $owned->getModel()->getQualifiedKeyName();
            $rule->where(fn (Builder $query) => $query->whereIn($name, $owned->select($name)->toBase()));
        }
        if ($lookup->where !== null) {
            $rule->where($lookup->where);
        }

        // A page of a record writes what its input's own class names.
        $record = $resource instanceof PageResource ? $resource->parentRecord() : null;
        if ($rule instanceof Unique && $record instanceof $model) {
            $key = $record->getKey();
        } elseif ($model !== $own) {
            $key = null;
        }
        if ($rule instanceof Unique && $key !== null) {
            // Laravel's `ignore()` takes a key of 0 for none.
            $rule->where(fn (Builder $query) => $query->where((new $model)->getKeyName(), '<>', $key));
        }

        return $rule;
    }
}
