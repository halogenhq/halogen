<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Ai\ProgramOperation;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\MorphKey;
use Halogen\GlobalSearch\Palette;
use Halogen\Http\Catalog;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordQuery;
use Halogen\Http\RelatedCells;
use Halogen\Http\ResourceAccess;
use Halogen\Http\Undos;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Records\Exposed;
use Halogen\Records\ProgramActions;
use Halogen\Records\ProgramGate;
use Halogen\Records\ProgramRecords;
use Halogen\Records\ShownRun;
use Halogen\Records\StaleVersion;
use Halogen\Schema\Absent;
use Halogen\Schema\Status;
use Halogen\Support\Offered;
use Halogen\Table\Column;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;

/**
 * Lists, reads and writes a resource's records for an AI client.
 *
 * @internal
 */
final readonly class RecordTools
{
    private const int CURSOR_SECONDS = 3600;

    public function __construct(
        private Reach $reach,
        private Seals $seals,
        private ProgramRecords $records,
        private ProgramActions $actions,
        private ProgramGate $gate,
        private PanelResources $resources,
        private ResourceAccess $access,
        private RecordForm $form,
        private RecordEntries $entries,
        private PanelPages $pages,
        private RelatedCells $urls,
        private Questions $questions,
        private Palette $palette,
        private WriteCards $cards,
        private Undos $undos,
    ) {}

    public function list(Arguments $asked): ToolReply
    {
        $at = $this->reach->target($asked, ProgramOperation::ViewAny);
        $query = $this->query($asked, $at->resource->path());
        try {
            $listed = $this->records->listed($at, [...$query, 'summaries' => $asked->isOn('summaries')], $at->resource->path(), isCounted: true);
        } catch (ValidationException $invalid) {
            throw ToolError::ofInput($invalid, 'list');
        }
        $columns = $listed->table->columns;
        $labels = $at->representation() === null
            ? ShownComponents::in(array_map(fn (Column $column) => $column->toSchema(Absent::Property), $columns), array_map(fn (Column $column): string => $column->name(), $columns))
            : ShownComponents::in([], []);
        $isVersioned = $at->isVersioned() && array_any($this->actions->opened($at), fn (BoundAction $action): bool => $action->isVersioned());
        $records = [];
        foreach ($listed->rows as [$record, $attributes]) {
            $records[] = [
                'key' => ProgramRecords::key($record),
                'title' => $this->records->title($at, $record),
                'url' => $this->urls->page($at->resource, $record),
                'attributes' => (object) array_map(ShownComponents::cut(...), $labels->labelled($attributes)),
                ...($isVersioned ? ['version' => $this->records->version($at, $record)] : []),
            ];
        }
        $page = $listed->pagination;
        $next = match (true) {
            isset($page['next_cursor']) => ['cursor' => $page['next_cursor']],
            isset($page['next_page_url']) => ['page' => (is_int($page['current_page'] ?? null) ? $page['current_page'] : 1) + 1],
            default => null,
        };

        return ToolReply::of("a page of the records of `{$at->resource->slug()}`", [
            'resource' => $at->resource->slug(),
            'records' => $records,
            'count' => $listed->count[0],
            'countIsCapped' => $listed->count[1],
            'next' => $next === null ? null : $this->seals->seal('cursor', ['list' => $at->resource->path(), 'query' => [...array_diff_key($query, ['page' => true, 'cursor' => true]), ...$next]], self::CURSOR_SECONDS),
            'groups' => $listed->groups,
            'summaries' => $listed->summaries,
        ]);
    }

    public function get(Arguments $asked): ToolReply
    {
        $at = $this->reach->target($asked, ProgramOperation::View);
        $record = $this->records->find($at, $asked->required('key'));
        $attributes = $this->records->read($at, $record);
        $labels = $this->labels($at, $record, array_keys($attributes));
        [$slug, $key, $field] = [$at->resource->slug(), ProgramRecords::key($record), $asked->text('field')];
        $about = "the record `{$key}` of `{$slug}`";
        if ($field !== null) {
            return array_key_exists($field, $attributes)
                ? ToolReply::of($about, ['resource' => $slug, 'key' => $key, 'field' => $field, 'value' => $labels->value($field, $attributes[$field])])
                : throw new ToolError('invalid', "The record has no attribute `{$field}` that you may read.".Offered::names('attributes', array_keys($attributes)));
        }

        return ToolReply::of($about, [
            'resource' => $slug,
            'key' => $key,
            'title' => $this->records->title($at, $record),
            'url' => $this->urls->page($at->resource, $record),
            'attributes' => (object) array_map(ShownComponents::cut(...), $labels->labelled($attributes)),
            'version' => $this->records->version($at, $record),
            'related' => $this->related($at, $record),
        ]);
    }

    public function search(Arguments $asked): ToolReply
    {
        $query = trim($asked->required('query'));
        $found = $this->palette->timed(array_map(fn (array $searched): Closure => function () use ($searched, $query): array {
            [$at, $declared] = $searched;
            // A closure of the host's may read what the resource withholds.
            $isWhole = $at->access->withheld === [] && $at->representation() === null;
            $records = array_filter($this->palette->records($at->resource, $declared, $query), fn (Model $record): bool => $this->gate->reads($at, $record));

            return array_map(fn (Model $record): array => [
                'resource' => $at->resource->slug(),
                'key' => ProgramRecords::key($record),
                'title' => $isWhole && $declared->title !== null ? ($declared->title)($record) : $this->records->title($at, $record),
                'url' => $this->urls->page($at->resource, $record),
                'details' => (object) ($isWhole && $declared->details !== null ? ($declared->details)($record) : []),
            ], $records);
        }, $this->reach->searched()));

        return ToolReply::of('the records that the search found', ['results' => array_merge(...$found)]);
    }

    public function create(Arguments $asked, Approval $approval): ToolReply
    {
        $at = $this->reach->target($asked, ProgramOperation::Create);
        try {
            if ($approval->isMissing()) {
                $writes = $this->cards->ofCreate($this->records->checkCreate($at, $asked->map('values')));

                return ToolReply::asks(new Proposal($writes->summary, null, [], writes: $writes));
            }
            $record = $this->records->create($at, $asked->map('values'));
        } catch (ValidationException $invalid) {
            throw ToolError::ofInput($invalid, 'values');
        }

        return $this->saved($at, $record, "the record that was created in `{$at->resource->slug()}`");
    }

    public function update(Arguments $asked, Approval $approval): ToolReply
    {
        $at = $this->reach->target($asked, ProgramOperation::Update);
        $record = $this->records->find($at, $asked->required('key'));
        $sent = $asked->text('version');
        $matches = fn (int|string|null $version): bool => $version === null || (string) $version === ($sent
            ?? throw new ToolError('invalid', 'The input isn\'t valid: version.', ['fields' => ['version' => ['This write requires the record\'s `version`, as get-record gave it.']]]));
        try {
            if ($approval->isMissing()) {
                $writes = $this->cards->ofUpdate($at, $record, $this->records->checkUpdate($at, $record, $asked->map('values'), $matches));

                return ToolReply::asks(new Proposal($writes->summary, null, [ProgramRecords::key($record)], writes: $writes));
            }
            $saved = $this->records->update($at, $record, $asked->map('values'), $matches);
        } catch (StaleVersion $stale) {
            throw $this->stale($stale);
        } catch (ValidationException $invalid) {
            throw ToolError::ofInput($invalid, 'values');
        }

        return $this->saved($at, $saved, "the record of `{$at->resource->slug()}` that was saved");
    }

    public function delete(Arguments $asked, Approval $approval): ToolReply
    {
        $at = $this->reach->target($asked, ProgramOperation::Delete);
        // Before the record, which the same yes may have deleted.
        $isApproved = ! $approval->isMissing(true);
        $record = $this->records->find($at, $asked->required('key'));
        $key = ProgramRecords::key($record);
        $sent = $asked->text('version');
        $matches = fn (int|string|null $version): bool => $sent === null || $version === null || (string) $version === $sent;
        try {
            if (! $isApproved) {
                $version = $this->records->checkDelete($at, $record, $matches);

                return ToolReply::asks(new Proposal(
                    $this->questions->record(Catalog::current()->message('actions.delete'), $this->records->title($at, $record)),
                    $this->pages->ofRecord($at, 'delete', $record, $sent),
                    [$key],
                    $sent === null && $version !== null ? (string) $version : null,
                    $approval->ofEveryWrite ? $this->cards->ofDelete($at, $record) : null,
                ));
            }
            $title = $this->records->title($at, $record);
            $this->records->delete($at, $record, $matches);
        } catch (StaleVersion) {
            throw new ToolError('stale', 'Someone saved the record after the version that you sent, so nothing was deleted. Read it again, then delete it with its current version if it should still go.');
        }

        return ToolReply::of("the record of `{$at->resource->slug()}` that was deleted", ['resource' => $at->resource->slug(), 'key' => $key, 'deleted' => true], label: $title, shown: $approval->ofEveryWrite ? $this->restorable($at, $record, $title) : null);
    }

    private function restorable(Exposed $at, Model $deleted, string $title): ShownRun
    {
        $toast = Notification::make(Str::ucfirst(Catalog::current()->message('resources.notifications.deleted', ['label' => $at->resource->modelLabel()])))->status(Status::Success)->body($title);

        return ShownRun::of($toast, fn (): Notification => $this->undos->offerRestore($at->resource, $toast, $deleted));
    }

    /** @return array<string, mixed> As the list's program query has it. */
    private function query(Arguments $asked, string $list): array
    {
        $cursor = $asked->text('cursor');
        if ($cursor === null) {
            return array_filter([
                'tab' => $asked->text('tab'),
                'lens' => $asked->text('lens'),
                'search' => $asked->text('search'),
                'filter' => $asked->map('filters'),
                'sort' => $asked->text('sort'),
                'group' => $asked->text('group'),
                'per_page' => $asked->text('per_page'),
            ], fn (mixed $part): bool => $part !== null && $part !== []);
        }
        if (array_diff($asked->names(), ['resource', 'parent', 'cursor', 'summaries']) !== []) {
            throw new ToolError('invalid', 'The input isn\'t valid: cursor.', ['fields' => ['cursor' => ['A cursor reads on the list it came from: send it alone.']]]);
        }
        $held = $this->seals->open('cursor', $cursor);
        if ($held === null || $held['list'] !== $list || ! is_array($held['query'])) {
            throw new ToolError('expired_cursor', 'The cursor has expired, or came from another list: list the records again.');
        }

        /** @var array<string, mixed> */
        return $held['query'];
    }

    /** @param list<string> $names */
    private function labels(Exposed $at, Model $record, array $names): ShownComponents
    {
        $infolist = $at->resource->resolveInfolist();

        return match (true) {
            $at->representation() !== null => ShownComponents::in([], []),
            $infolist !== null => ShownComponents::in($this->entries->infolist($at->resource, $infolist, $record)->infolist, $names),
            default => ShownComponents::in($at->resource->resolveForm()->toSchema($this->access->form($at->resource, $this->form->fields($at->resource, $record), $record)), $names),
        };
    }

    /** @return list<array{field: string, resource: string, key: string}> The records whose keys the user sees and that the program may read. */
    private function related(Exposed $at, Model $record): array
    {
        if ($at->representation() !== null) {
            return [];
        }
        $related = [];
        $fields = array_filter($this->form->fields($at->resource, $record), fn (Field $field): bool => ! $at->resource->withholds($field->name(), $field->column));
        foreach ($fields as $field) {
            if (! $field instanceof ChoosesRecords || $field->link() !== null) {
                continue;
            }
            $type = $field instanceof MorphKey ? $record->getAttribute($field->typeName) : null;
            $offered = $field->relatedRecords(is_string($type) ? $type : null);
            $key = $record->getAttribute($field->name());
            $resource = $offered === null ? null : $this->resources->ofModel($offered->model);
            // One under a parent is read through it, whose key this doesn't tell.
            if ($offered === null || $resource === null || $resource->parentResource() !== null || ! is_int($key) && ! is_string($key)) {
                continue;
            }
            $one = RecordQuery::whereKeyIs($resource->reachedQuery(), $offered->key, $key)->first();
            if ($one !== null && $this->gate->reads($this->reach->at($resource), $one)) {
                $related[] = ['field' => $field->name(), 'resource' => $resource->slug(), 'key' => ProgramRecords::key($one)];
            }
        }

        return $related;
    }

    private function saved(Exposed $at, Model $record, string $about): ToolReply
    {
        return ToolReply::of($about, [
            'resource' => $at->resource->slug(),
            'key' => ProgramRecords::key($record),
            'title' => $this->records->title($at, $record),
            'url' => $this->urls->page($at->resource, $record),
            'saved' => true,
            'version' => $this->records->version($at, $record),
        ]);
    }

    private function stale(StaleVersion $stale): ToolError
    {
        $current = $this->records->readBack($stale->at, $stale->record);

        return new ToolError('stale', 'Someone saved the record after the version that you sent, so nothing was written. Read its current values, then update it again with its current version if the change still holds.', [
            ...($current === null ? [] : ['current' => (object) array_map(ShownComponents::cut(...), $current)]),
            'version' => $this->records->version($stale->at, $stale->record),
        ]);
    }
}
