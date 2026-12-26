<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Action\BoundAction;
use Halogen\Form\Field;
use Halogen\Form\ShownForm;
use Halogen\Http\RecordValues;
use Halogen\I18n\Translations;
use Halogen\Schema\Absent;
use Halogen\Schema\ActivityChange;
use Halogen\Schema\ContentLocale;
use Halogen\Schema\Operation;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * What the user may read of the entries of one record, or of one page: the fields that they see in its form.
 *
 * @internal
 *
 * @phpstan-import-type Change from ActivityRecorder
 */
final readonly class ActivityProjection
{
    /** @var array<string, Field> */
    public array $fields;

    /**
     * @param  Model  $holder  Holds the fields' columns.
     * @param  array<string, BoundAction>  $actions  By the event that a run of each is logged as.
     */
    public function __construct(public string $label, private ShownForm $form, private Model $holder, public array $actions, private RecordValues $values)
    {
        $fields = [];
        foreach ($form->fields() as $field) {
            // Of two fields that write one column, each on a page of its own, the edit page's tells of its changes.
            if (! ($fields[$field->name()] ?? null)?->showsOn(Operation::Edit)) {
                $fields[$field->name()] = $field;
            }
        }
        $this->fields = $fields;
    }

    /**
     * @param  list<Change>  $changes
     * @return list<ActivityChange> Those of the fields, then what an action reported, each under the label that it gave.
     */
    public function changes(array $changes): array
    {
        $reported = array_filter($changes, fn (array $change): bool => isset($change['label']));
        $written = array_diff_key($changes, $reported);
        $kept = array_combine(array_column($written, 'field'), $written);
        $shown = [];
        foreach ($this->fields as $name => $field) {
            $change = $kept[$name] ?? null;
            if ($change === null) {
                continue;
            }
            // One that the model came to hide or to encrypt since stays as secret as it is today.
            $isMasked = isset($change['masked']) || $field->isWriteOnly() || ActivityRecorder::isSecret($this->holder, $name);
            [$new, $old] = $isMasked ? [null, null] : [$this->shown($field, $change['new']), $this->shown($field, $change['old'])];
            $locales = $field->isTranslatable() && ! $isMasked ? Translations::current()->toSchema()->available ?? [] : [];
            if ($locales !== []) {
                array_push($shown, ...$this->byLocale($field, (array) $new, (array) $old, $locales));

                continue;
            }
            $shown[] = new ActivityChange(
                field: $name,
                label: $field->resolvedLabel(),
                new: $new,
                old: $old,
                component: $isMasked ? Absent::Property : $this->form->draw([$field])[0] ?? Absent::Property,
                masked: $isMasked ? true : Absent::Property,
            );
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

    /** As the form of the record holds it. */
    private function shown(Field $field, mixed $value): mixed
    {
        $name = $field->name();

        return $value === null ? null : $this->values->encode([$field], $this->values->hydrate($this->holder, [$field], [$name => $value]))[$name] ?? null;
    }
}
