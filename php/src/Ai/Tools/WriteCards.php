<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Action\BoundAction;
use Halogen\ActivityLog\ActivityReader;
use Halogen\ActivityLog\ActivityRecorder;
use Halogen\Ai\ProgramOperation;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Form\Field;
use Halogen\Http\ActionSchema;
use Halogen\Http\Catalog;
use Halogen\Http\ListTables;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordValues;
use Halogen\Http\RelatedCells;
use Halogen\Http\ResourceAccess;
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
        return $this->of($at, Catalog::current()->message('actions.save'), [ProgramRecords::key($record)], $this->changes($save), $this->beside($save));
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
     * What the save changes of the record's columns. A secret shows what the model wrote, and nothing of what was there.
     *
     * @return list<ActivityChange>
     */
    private function changes(WritePreview $save): array
    {
        $resource = $save->at->resource;

        return array_map(
            fn (ActivityChange $change): ActivityChange => $change->masked === true
                ? new ActivityChange($change->field, $change->label, $save->values[$change->field] ?? null, null, masked: true)
                : $change,
            $this->activity->projection($resource, $save->before)->changes($this->recorder->changes($resource, $save->before, $save->after)),
        );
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

        return $this->inputs($resource, array_values($fields), $save->values, $save->before);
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
