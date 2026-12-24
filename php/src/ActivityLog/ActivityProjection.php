<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Action\BoundAction;
use Halogen\Form\Field;
use Halogen\Form\ShownForm;
use Halogen\Http\RecordValues;
use Halogen\Schema\Absent;
use Halogen\Schema\ActivityChange;
use Illuminate\Database\Eloquent\Model;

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
        $fields = $form->fields();
        $this->fields = array_combine(array_map(fn (Field $field): string => $field->name(), $fields), $fields);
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
            $shown[] = new ActivityChange(
                field: $name,
                label: $field->resolvedLabel(),
                new: $isMasked ? null : $this->shown($field, $change['new']),
                old: $isMasked ? null : $this->shown($field, $change['old']),
                component: $isMasked ? Absent::Property : $this->form->draw([$field])[0] ?? Absent::Property,
                masked: $isMasked ? true : Absent::Property,
            );
        }

        foreach ($reported as $change) {
            $shown[] = new ActivityChange($change['field'], $change['label'], $change['new'], $change['old'], masked: isset($change['masked']) ? true : Absent::Property);
        }

        return $shown;
    }

    /** As the form of the record holds it. */
    private function shown(Field $field, mixed $value): mixed
    {
        $name = $field->name();

        return $value === null ? null : $this->values->encode([$field], $this->values->hydrate($this->holder, [$field], [$name => $value]))[$name] ?? null;
    }
}
