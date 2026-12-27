<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Form\Field;
use Halogen\Form\ItemForm;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Form\ShownForm;
use Halogen\Http\RecordValues;
use Halogen\I18n\Translations;
use Halogen\Relations\RegisteredManager;
use Halogen\Schema\Absent;
use Halogen\Schema\ActivityChange;
use Halogen\Schema\Component;
use Halogen\Schema\ContentLocale;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Support\JsonOrder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * What the user may read of the entries of one record, or of one page: the fields that they see in its form.
 *
 * @internal
 *
 * @phpstan-import-type Change from ActivityRecorder
 * @phpstan-import-type Beside from RecordTitles
 */
final readonly class ActivityProjection
{
    /** @var array<string, Field> */
    public array $fields;

    /**
     * @param  Model  $holder  Holds the fields' columns.
     * @param  array<string, BoundAction>  $actions  By the event that a run of each is logged as.
     * @param  Closure(string): ?string  $managerLabel  Of the relation manager that a change is of, or null for one that the user doesn't see.
     */
    public function __construct(public string $label, private ShownForm $form, private Model $holder, public array $actions, private RecordValues $values, private Closure $managerLabel)
    {
        $this->fields = self::byName($form->fields());
    }

    /**
     * @param  list<Field>  $fields
     * @return array<string, Field>
     */
    private static function byName(array $fields): array
    {
        $named = [];
        foreach ($fields as $field) {
            // Of two fields that write one column, each on a page of its own, the edit page's tells of its changes.
            if (! ($named[$field->name()] ?? null)?->showsOn(Operation::Edit)) {
                $named[$field->name()] = $field;
            }
        }

        return $named;
    }

    /**
     * @param  list<Change>  $changes
     * @param  string|null  $tenant  The tenant of the entry.
     * @return list<ActivityChange> Those of the fields, then what a relation manager linked, and what an action reported, each under the label that it gave.
     */
    public function changes(array $changes, NamedRecords $named, ?string $tenant): array
    {
        $reported = array_filter($changes, fn (array $change): bool => isset($change['label']));
        $written = array_diff_key($changes, $reported);
        $kept = array_combine(array_column($written, 'field'), $written);
        $beside = ['old' => array_column($written, 'old', 'field'), 'new' => array_column($written, 'new', 'field')];
        $shown = [];
        foreach ($this->fields as $name => $field) {
            if ($field instanceof RelatedRecord) {
                array_push($shown, ...$this->ofLayout($field, $kept, $named, $tenant));

                continue;
            }
            $change = $kept[$name] ?? null;
            if ($change === null) {
                continue;
            }
            // One that the model came to hide or to encrypt since stays as secret as it is today.
            $isMasked = isset($change['masked']) || $field->isWriteOnly() || ActivityRecorder::isSecret($this->holder, $name);
            [$new, $old] = $isMasked ? [null, null] : array_map(fn (mixed $value): mixed => $this->shown($field, $this->reached($field, $value, $name, $named, $tenant)), [$change['new'], $change['old']]);
            if (! $isMasked && self::isKept($field, $old, $new)) {
                continue;
            }
            $locales = $field->isTranslatable() && ! $isMasked ? Translations::current()->toSchema()->available ?? [] : [];
            if ($locales !== []) {
                array_push($shown, ...$this->byLocale($field, (array) $new, (array) $old, $locales));

                continue;
            }
            $shown[] = $isMasked
                ? new ActivityChange($name, $field->resolvedLabel(), null, null, masked: true)
                : self::change($field, [...$change, 'old' => $old, 'new' => $new], $this->form->draw([$field])[0] ?? Absent::Property, $named, $beside, $tenant);
        }

        foreach ($written as $change) {
            $label = RegisteredManager::isProp($change['field']) ? ($this->managerLabel)($change['field']) : null;
            if ($label !== null) {
                $titles = $named->linked($change, $tenant);
                $shown[] = new ActivityChange($change['field'], $label, $change['new'], $change['old'], optionLabels: $titles === [] ? Absent::Property : new Map([$change['field'] => $titles]));
            }
        }

        foreach ($reported as $change) {
            $shown[] = new ActivityChange($change['field'], $change['label'], $change['new'], $change['old'], masked: isset($change['masked']) ? true : Absent::Property);
        }

        return $shown;
    }

    /** The field that a change is of: its own, or one language of a translatable field, as `summary.vi`. */
    public function fieldOf(string $change): ?Field
    {
        $field = $this->fields[Str::before($change, '.')] ?? null;

        return $this->fields[$change] ?? ($field?->isTranslatable() === true ? $field : null);
    }

    /**
     * A change for each language whose value the write changed.
     *
     * @param  array<array-key, mixed>  $new
     * @param  array<array-key, mixed>  $old
     * @param  list<ContentLocale>  $locales
     * @return list<ActivityChange>
     */
    private function byLocale(Field $field, array $new, array $old, array $locales): array
    {
        $component = $field->inOneLanguage()->withActions($this->form)->toSchema();
        $changes = array_map(fn (ContentLocale $locale): ActivityChange => new ActivityChange(
            field: "{$field->name()}.{$locale->code}",
            label: "{$field->resolvedLabel()} ({$locale->label})",
            new: $new[$locale->code] ?? null,
            old: $old[$locale->code] ?? null,
            component: $component,
        ), $locales);

        return array_values(array_filter($changes, fn (ActivityChange $change): bool => $change->new !== $change->old));
    }

    /**
     * What a write changed of the related record that a layout edits, by its fields.
     *
     * @param  array<string, Change>  $kept
     * @return list<ActivityChange>
     */
    private function ofLayout(RelatedRecord $layout, array $kept, NamedRecords $named, ?string $tenant): array
    {
        [$name, $form, $shown] = [$layout->name(), $layout->itemForms()[0], []];
        $change = $kept[$name] ?? ['field' => $name, 'old' => null, 'new' => null];
        [$old, $new] = array_map(fn (mixed $value): array => $form->values((array) $this->reached($layout, $value, $name, $named, $tenant)), [$change['old'], $change['new']]);
        foreach (self::byName($form->fields) as $own => $field) {
            $label = "{$layout->resolvedLabel()}: {$field->resolvedLabel()}";
            $isIn = array_key_exists($own, $old) || array_key_exists($own, $new);
            if (isset($kept["{$name}.{$own}"]) || $isIn && ($field->isWriteOnly() || self::isSecretOf($form, $own))) {
                $shown[] = new ActivityChange("{$name}.{$own}", $label, null, null, masked: true);

                continue;
            }
            $sides = array_map(fn (array $side): mixed => isset($side[$own]) ? $this->values->encode([$field], [$own => $side[$own]])[$own] : null, ['old' => $old, 'new' => $new]);
            if (! JsonOrder::same($sides['old'], $sides['new']) && ! self::isKept($field, ...array_values($sides))) {
                $shown[] = self::change($field, [...$change, ...$sides, 'field' => $own], $field->withActions($this->form)->toSchema(), $named, ['old' => $old, 'new' => $new], $tenant, "{$name}.", $label);
            }
        }

        return $shown;
    }

    /**
     * The value with the related items that the user reaches, each with its key and the fields that they see.
     */
    private function reached(Field $field, mixed $value, string $place, NamedRecords $named, ?string $tenant): mixed
    {
        if (! $field instanceof ListField || $field->isJson() || ! is_array($value)) {
            return $value;
        }
        $items = [];
        foreach ($field->itemsIn($value) as $item) {
            $form = is_array($item) ? $field->itemForm($item) : null;
            // Every row of a join table shows.
            $isShown = $form === null ? null : ($form->key === null ? true : $named->showsItem($place, $item[$form->key] ?? null, $tenant));
            if ($form === null || $isShown === null) {
                continue;
            }
            $holder = new ($form->class);
            assert($holder instanceof Model);
            [$held, $seen] = [$form->values($item), []];
            foreach ($isShown ? $form->fields : [] as $one) {
                $name = $one->name();
                if (array_key_exists($name, $held) && ! $one->isWriteOnly() && ! self::isSecretOf($form, $name)) {
                    $read = $this->reached($one, $held[$name], $form->schemaPath($place).$name, $named, $tenant);
                    $seen[$name] = $read === null ? null : $this->values->hydrate($holder, [$one], [$name => $read])[$name] ?? null;
                }
            }
            $items[] = $form->with($item, $seen);
        }

        return $field->withItems($items);
    }

    /** Whether the reader sees nothing of what a write changed of a list. */
    private static function isKept(Field $field, mixed $old, mixed $new): bool
    {
        return $field instanceof ListField && ($field->isJson() ? JsonOrder::same($old, $new) : JsonOrder::same($old ?? [], $new ?? []));
    }

    /** Whether the model of the items came to hide or to encrypt the attribute. */
    private static function isSecretOf(ItemForm $form, string $name): bool
    {
        $model = new ($form->class);

        return $model instanceof Model && ActivityRecorder::isSecret($model, $name);
    }

    /**
     * @param  Change  $change  With the values that the user sees.
     * @param  Beside  $beside
     */
    private static function change(Field $field, array $change, Component|Absent $component, NamedRecords $named, array $beside, ?string $tenant, string $prefix = '', ?string $label = null): ActivityChange
    {
        $keys = iterator_to_array(self::itemKeys($field, $prefix.$field->name()));
        $titles = $named->titles($field, $change, $beside, $tenant, $prefix);

        return new ActivityChange(
            field: $prefix.$field->name(),
            label: $label ?? $field->resolvedLabel(),
            new: $change['new'],
            old: $change['old'],
            component: $component,
            itemKeys: $keys === [] ? Absent::Property : new Map($keys),
            optionLabels: $titles === [] ? Absent::Property : new Map($titles),
        );
    }

    /** @return iterable<string, string> What the items of the field's lists of related records hold their keys under, by the list's place. */
    private static function itemKeys(Field $field, string $place): iterable
    {
        if (! $field instanceof ListField || $field->isJson()) {
            return;
        }
        $key = $field instanceof Repeater ? $field->keyName() : null;
        if ($key !== null) {
            yield $place => $key;
        }
        foreach ($field->itemForms() as $form) {
            foreach ($form->fields as $one) {
                yield from self::itemKeys($one, $form->schemaPath($place).$one->name());
            }
        }
    }

    /** As the form of the record holds it. */
    private function shown(Field $field, mixed $value): mixed
    {
        $name = $field->name();

        return $value === null ? null : $this->values->encode([$field], $this->values->hydrate($this->holder, [$field], [$name => $value]))[$name] ?? null;
    }
}
