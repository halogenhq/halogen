<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Eloquent\Trash;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Form\FormTree;
use Halogen\Http\Catalog;
use Halogen\Http\Links;
use Halogen\Http\RelatedItems;
use Halogen\Http\ResourceAccess;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\ActivityChange;
use Halogen\Schema\ActivityKind;
use Halogen\Schema\Operation;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;

/**
 * What the user may put back of a record's earlier values.
 *
 * @internal
 */
final readonly class ActivityRestore
{
    private const int MAX_FIELDS = 200;

    /** @param \Halogen\Resource<Model> $resource */
    private function __construct(private Resource $resource, private Model $record, private ActivityProjection $projection) {}

    /**
     * Null where the resource isn't restorable, the record is locked or in the trash, or the user may not update it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public static function offered(Resource $resource, Model $record, ActivityProjection $projection, ResourceAccess $access): ?self
    {
        return $resource->isRestorable() && ! Trash::holds($record) && $resource->formLocked($record) === null && $access->allows($resource, 'update', $record)
            ? new self($resource, $record, $projection)
            : null;
    }

    /**
     * Why the entry's change of the field can't be put back, as a key under `activity.restore`. Null where it can.
     *
     * @param  list<ActivityChange>  $shown  The entry's changes that the user sees.
     */
    public function refusal(ActivityLogEntry $entry, array $shown, string $name): ?string
    {
        $change = array_find($shown, fn (ActivityChange $change): bool => $change->field === $name);
        $name = $this->projection->fieldOf($name)?->name() ?? $name;
        $declared = $this->resource->resolveForm()->fields;
        $field = array_find($declared, fn (Field $field): bool => $field->name() === $name);

        return match (true) {
            $field === null || $field->isInput() && ! $field->isWriteOnly() => 'not_kept',
            $field->isWriteOnly(), $change?->masked === true, ActivityRecorder::isSecret($this->record, $name) => 'secret',
            array_any(iterator_to_array(FormTree::declared([$field])), fn (Field $one): bool => $one instanceof FileUpload) => 'file',
            isset(Links::of([$field])[$name]), isset(RelatedItems::of([$field])[$name]), $field->related !== null => 'relation',
            ! ($this->projection->fields[$name] ?? null)?->writesOn(Operation::Edit) => 'forbidden',
            ! self::keepsEarlier($entry) || $change === null || $change->component === Absent::Property => 'not_kept',
            default => null,
        };
    }

    /**
     * The values that go back: those of the fields that the user asked for, or else each that they may restore.
     *
     * @param  array<mixed>|null  $asked
     * @return array<string, mixed>
     *
     * @throws ValidationException
     */
    public function values(ActivityLogEntry $entry, ?array $asked): array
    {
        $shown = array_values(array_filter($this->projection->changes($entry->changes, NamedRecords::none(), $entry->tenant), fn (ActivityChange $change): bool => $change->component !== Absent::Property || $change->masked === true));
        $old = array_combine(array_map(fn (ActivityChange $change): string => $change->field, $shown), array_map(fn (ActivityChange $change): mixed => $change->old, $shown));
        $names = array_values(array_unique(array_filter($asked ?? array_keys($old), is_string(...))));
        $refusals = [];
        foreach (count($names) > self::MAX_FIELDS ? [] : $names as $name) {
            $reason = $this->refusal($entry, $shown, $name);
            if ($reason !== null) {
                $refusals[$name] = Catalog::current()->message("activity.restore.{$reason}", ['label' => $this->projection->fieldOf($name)?->resolvedLabel() ?? $name]);
            }
        }
        if ($asked !== null && $refusals !== []) {
            throw ValidationException::withMessages($refusals);
        }
        $names = array_values(array_diff($names, array_keys($refusals)));
        if ($names === [] || count($names) > self::MAX_FIELDS) {
            throw ValidationException::withMessages(['fields' => Catalog::current()->message('activity.restore.none')]);
        }

        $values = $byLanguage = [];
        foreach ($names as $name) {
            $field = $this->projection->fieldOf($name)?->name() ?? $name;
            if ($field === $name) {
                $values[$name] = $old[$name];
            } else {
                // The write keeps the languages that the restore leaves out.
                $byLanguage[$field][Str::after($name, '.')] = $old[$name];
            }
        }

        return [...$values, ...$byLanguage];
    }

    /** An update and a run of an action on the record hold what each field held before. */
    private static function keepsEarlier(ActivityLogEntry $entry): bool
    {
        $kind = LoggedEvent::tryFrom($entry->event)?->kind();

        return $kind === null || $kind === ActivityKind::Updated;
    }
}
