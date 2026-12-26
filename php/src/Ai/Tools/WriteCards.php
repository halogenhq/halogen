<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Action\BoundAction;
use Halogen\ActivityLog\ActivityReader;
use Halogen\ActivityLog\ActivityRecorder;
use Halogen\Ai\ProgramOperation;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Form\Field;
use Halogen\Form\ListField;
use Halogen\Form\Repeater;
use Halogen\Http\ActionSchema;
use Halogen\Http\Catalog;
use Halogen\Http\Links;
use Halogen\Http\ListTables;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordValues;
use Halogen\Http\RelatedCells;
use Halogen\Http\RelatedFields;
use Halogen\Http\RelatedItems;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\Records\Exposed;
use Halogen\Records\ProgramRecords;
use Halogen\Records\WritePreview;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\ActivityChange;
use Halogen\Schema\CardRole;
use Halogen\Schema\ProposalInput;
use Halogen\Schema\ProposalRecord;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * What the assistant's card shows of a write that waits for the user, as they see the panel.
 *
 * @internal
 */
final readonly class WriteCards
{
    private const int RECORDS = 10;

    private const int DESCRIPTION_LENGTH = 160;

    public function __construct(
        private ProgramRecords $records,
        private RecordValues $values,
        private RecordForm $form,
        private ActionSchema $schema,
        private ActivityRecorder $recorder,
        private ActivityReader $activity,
        private RelatedCells $urls,
        private ListTables $tables,
        private ResourceAccess $access,
        private RelatedItems $items,
        private RelatedFields $related,
        private PanelResources $resources,
    ) {}

    public function ofCreate(WritePreview $save): Writes
    {
        $catalog = Catalog::current();
        $label = $catalog->message('actions.create');

        return new Writes(
            $label,
            Str::ucfirst($catalog->message('assistant.proposal.summary.create', ['action' => $label, 'label' => $save->at->resource->modelLabel()])),
            changes: $this->changes($save),
            input: $this->beside($save),
        );
    }

    public function ofUpdate(Exposed $at, Model $record, WritePreview $save): Writes
    {
        $dropped = $this->dropped($save, $record);

        return $this->of($at, Catalog::current()->message('actions.save'), [ProgramRecords::key($record)], $this->changes($save), [...$this->beside($save), ...$dropped], isDestructive: $dropped !== []);
    }

    public function ofDelete(Exposed $at, Model $record): Writes
    {
        return $this->of($at, Catalog::current()->message('actions.delete'), [ProgramRecords::key($record)], isDestructive: true, isUndoable: $this->restores($at->resource, [$record]));
    }

    /**
     * @param  list<string>  $keys  None for an action that runs on no record.
     * @param  array<string, mixed>  $input
     */
    public function ofRun(Exposed $at, BoundAction $action, string $label, array $keys, array $input): Writes
    {
        $trashes = $action->isBuiltin('delete')
            && $this->restores($at->resource, array_values(array_filter(array_map(fn (string $key): ?Model => $this->record($at->resource, $key), $keys))));

        return $this->of($at, $label, $keys, input: $this->input($at->resource, $action, $input), isDestructive: Reach::destroys($action), isUndoable: $trashes || ($action->own()->isUndoable ?? false));
    }

    /**
     * @param  \Halogen\Resource<Model>  $page
     * @param  array<string, mixed>  $input
     */
    public function ofPanel(Resource $page, BoundAction $action, string $label, array $input): Writes
    {
        return new Writes($label, $label, input: $this->input($page, $action, $input), isDestructive: Reach::destroys($action), isUndoable: false);
    }

    /**
     * @param  Exposed  $related  The resource of the related records, as the program reads them.
     * @param  \Halogen\Resource<Model>  $managed
     * @param  list<string>  $keys
     * @param  string  $place  Whose relation changes.
     * @param  array<string, mixed>  $input
     */
    public function ofRelation(Exposed $related, Resource $managed, BoundAction $action, string $label, array $keys, string $place, array $input): Writes
    {
        return $this->of($related, $label, $keys, input: $this->input($managed, $action, $input), isDestructive: Reach::destroys($action), isUndoable: false, place: $place);
    }

    /**
     * @param  list<string>  $keys
     * @param  list<ActivityChange>  $changes
     * @param  list<ProposalInput>  $input
     */
    private function of(Exposed $at, string $label, array $keys, array $changes = [], array $input = [], bool $isDestructive = false, ?bool $isUndoable = null, string $place = ''): Writes
    {
        $records = array_map(fn (string $key): ProposalRecord => $this->named($at, $key), array_slice($keys, 0, self::RECORDS));
        $catalog = Catalog::current();
        $summary = match (count($keys)) {
            0 => $label,
            1 => $catalog->message('assistant.proposal.summary.record', ['action' => $label, 'record' => Questions::quoted($records[0]->title).$place]),
            default => $catalog->choice('assistant.proposal.summary.records', count($keys), ['action' => $label, 'label' => $at->resource->pluralModelLabel().$place]),
        };

        return new Writes($label, $summary, $records, count($keys), $changes, $input, $isDestructive, $isUndoable);
    }

    /** @return array{string, string|null} The record's title, with the page where the user opens it. */
    public function titleOf(Exposed $at, string $key): array
    {
        $named = $this->named($at, $key);

        return [$named->title, is_string($named->url) ? $named->url : null];
    }

    private function named(Exposed $at, string $key): ProposalRecord
    {
        $record = $this->record($at->resource, $key);
        if ($record === null || ! $at->grants(ProgramOperation::View) || ! $this->access->allows($at->resource, 'view', $record)) {
            return new ProposalRecord($key);
        }

        return new ProposalRecord($this->records->title($at, $record), $this->description($at, $record) ?? Absent::Property, $this->urls->page($at->resource, $record) ?? Absent::Property);
    }

    private function description(Exposed $at, Model $record): ?string
    {
        if ($at->representation() !== null) {
            return null;
        }
        $column = array_find($this->tables->of($at->resource)->columns, fn ($column): bool => $column->card === CardRole::Description);
        $name = $column?->column instanceof ModelColumn ? $column->name() : null;
        if ($name === null || $at->resource->withholds($name, $column->column) || ActivityRecorder::isSecret($record, $name)) {
            return null;
        }
        $text = $this->values->attributes($record, [$name])[$name] ?? null;
        $line = is_string($text) ? array_find(array_map(trim(...), preg_split('/\R/', $text) ?: []), fn (string $line): bool => $line !== '') : null;

        return $line === null ? null : Str::limit($line, self::DESCRIPTION_LENGTH, '…');
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function record(Resource $resource, string $key): ?Model
    {
        return RecordQuery::ofRoute($resource, $key)->first();
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Model>  $records
     */
    private function restores(Resource $resource, array $records): bool
    {
        return $records !== [] && $this->access->keepsDeleted($resource) && array_all($records, fn (Model $record): bool => $this->access->allows($resource, 'restore', $record));
    }

    /**
     * What the save changes of the record's columns, and of the values that other tables hold. A secret shows what the model wrote, and nothing of what was there.
     *
     * @return list<ActivityChange>
     */
    private function changes(WritePreview $save): array
    {
        $resource = $save->at->resource;
        $projection = $this->activity->projection($resource, $save->before);
        $shown = [];
        $changes = [
            ...$this->recorder->changes($resource, $save->before, $save->after),
            ...ActivityRecorder::ofRelated($this->related->changed($save->before, $projection->fields, $save->values, $this->values), isNew: $save->before === null),
        ];
        foreach ($this->activity->changes($resource, $projection, $changes) as $change) {
            $shown[$change->field][] = $change->masked === true
                ? new ActivityChange($change->field, $change->label, $save->values[$change->field] ?? null, null, masked: true)
                : $change;
        }
        foreach ($projection->fields as $name => $field) {
            if ($field instanceof ListField && $field->isJson() && ! $field->isWriteOnly() && ! ActivityRecorder::isSecret($save->after, $name)) {
                $held = fn (?Model $record): mixed => $record === null ? null : $this->values->attributes($record, [$name])[$name] ?? null;
                $shown[$name] = [...$shown[$name] ?? [], ...self::secrets($field, $name, $field->resolvedLabel(), $held($save->before), $held($save->after))];
            }
        }

        return array_merge(...array_values($shown));
    }

    /**
     * The secrets that a save sets in the items of a list, whose own change leaves them out.
     *
     * @return list<ActivityChange>
     */
    private static function secrets(ListField $list, string $path, string $label, mixed $before, mixed $after): array
    {
        [$before, $after, $set] = [$list->itemsIn($before), $list->itemsIn($after), []];
        foreach ($after as $index => $item) {
            $form = is_array($item) ? $list->itemForm($item) : null;
            if ($form === null) {
                continue;
            }
            $held = $before[$index] ?? null;
            [$old, $new] = [is_array($held) && $list->itemForm($held) === $form ? $form->values($held) : [], $form->values($item)];
            $place = is_int($index) ? "{$label} ".($index + 1) : $label;
            foreach ($form->fields as $field) {
                $name = $field->name();
                [$at, $called, $was, $is] = [$form->path($path, $index).$name, "{$place} · {$field->resolvedLabel()}", $old[$name] ?? null, $new[$name] ?? null];
                if ($field->isWriteOnly()) {
                    array_push($set, ...($was === $is ? [] : [new ActivityChange($at, $called, $is, null, masked: true)]));
                } elseif ($field instanceof ListField) {
                    array_push($set, ...self::secrets($field, $at, $called, $was, $is));
                }
            }
        }

        return $set;
    }

    /**
     * What the save takes that no column of the record holds: the form's inputs, and the related records.
     *
     * @return list<ProposalInput>
     */
    private function beside(WritePreview $save): array
    {
        $resource = $save->at->resource;
        $fields = array_filter($this->form->fields($resource, $save->before), fn (Field $field): bool => ActivityRecorder::leavesOut($resource->resolveForm()->fields, $field));

        // The card shows a list without items as empty, as it does a field without a value.
        return array_map(
            fn (ProposalInput $input): ProposalInput => $input->value === [] ? new ProposalInput($input->field, $input->label, null, $input->component) : $input,
            $this->inputs($resource, array_values($fields), $save->values, $save->before),
        );
    }

    /**
     * What the save deletes and unlinks, which the values that it keeps don't tell.
     *
     * @return list<ProposalInput>
     */
    private function dropped(WritePreview $save, Model $record): array
    {
        $catalog = Catalog::current();
        $fields = $this->form->fields($save->at->resource, $record);
        $links = Links::of($fields);
        $told = [];
        foreach ($fields as $field) {
            $kept = $save->values[$field->name()] ?? null;
            if (! is_array($kept)) {
                continue;
            }
            $dropped = match (true) {
                isset($links[$field->name()]) => ['unlinked' => Links::dropped($record, $links[$field->name()], $kept)],
                $field instanceof Repeater && ! $field->isJson() => $this->items->dropped($record, $field, $kept),
                default => [],
            };
            foreach ($dropped as $how => $counts) {
                foreach ($counts as $model => $count) {
                    $resource = $this->resources->ofModel($model);
                    $name = Str::snake(class_basename($model), ' ');
                    $told[] = new ProposalInput("{$field->name()}.{$how}.".count($told), $field->resolvedLabel(), $catalog->choice('assistant.proposal.summary.records', $count, [
                        'action' => $catalog->message($how === 'deleted' ? 'actions.delete' : 'actions.detach'),
                        'label' => $count === 1 ? $resource?->modelLabel() ?? $name : $resource?->pluralModelLabel() ?? Str::plural($name),
                    ]));
                }
            }
        }

        return $told;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $input
     * @return list<ProposalInput>
     */
    private function input(Resource $resource, BoundAction $action, array $input): array
    {
        return $this->inputs($resource, $this->schema->fields($resource, $action), $input, null);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return list<ProposalInput>
     */
    private function inputs(Resource $resource, array $fields, array $values, ?Model $record): array
    {
        $sent = array_values(array_filter($fields, fn (Field $field): bool => ($values[$field->name()] ?? null) !== null));
        $form = $this->schema->form($resource, $sent, $record);

        return array_map(fn (Field $field): ProposalInput => new ProposalInput(
            $field->name(),
            $field->resolvedLabel(),
            $values[$field->name()],
            $form->draw([$field])[0] ?? Absent::Property,
        ), $sent);
    }

    /**
     * The keys of the selected records that the user may run the action on, since the card counts what would change.
     *
     * @param  list<string>  $keys
     * @return list<string>
     *
     * @throws AuthorizationException
     */
    public function runnable(Exposed $at, BoundAction $action, array $keys): array
    {
        $refusal = null;
        $runnable = [];
        foreach ($keys as $key) {
            $record = $this->record($at->resource, $key);
            if ($record === null || ! $action->isVisible($record) || $action->isDisabled($record)) {
                continue;
            }
            $answer = $this->access->answers($at->resource, $action, $record);
            if ($answer->allowed()) {
                $runnable[] = $key;
            } else {
                $refusal ??= $answer;
            }
        }
        if ($runnable === []) {
            $refusal?->authorize();
            throw new ToolError('not_found', "None of the records that the call names can run `{$action->name}`.");
        }

        return $runnable;
    }
}
