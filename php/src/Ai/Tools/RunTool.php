<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Ai\AiAccess;
use Halogen\Ai\ProgramOperation;
use Halogen\Http\ActionSchema;
use Halogen\Http\RecordQuery;
use Halogen\Http\RelatedCells;
use Halogen\Records\Exposed;
use Halogen\Records\InsufficientScope;
use Halogen\Records\NothingToRunOn;
use Halogen\Records\ProgramActions;
use Halogen\Records\ProgramRecords;
use Halogen\Records\ProgramRelations;
use Halogen\Records\ReadyRun;
use Halogen\Records\Selection;
use Halogen\Records\ShownRun;
use Halogen\Records\StaleVersion;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\RegisteredManager;
use Halogen\Resource;
use Halogen\Schema\ActionRunResult;
use Halogen\Schema\AiScope;
use Halogen\Schema\Outcome;
use Halogen\Schema\RecordOutcome;
use Halogen\Support\Offered;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;

/**
 * Runs an action of a resource, of a relation or of the panel for an AI client.
 *
 * @internal
 */
final readonly class RunTool
{
    public function __construct(
        private Reach $reach,
        private ProgramActions $actions,
        private ProgramRelations $relations,
        private ProgramRecords $records,
        private ActionSchema $schema,
        private PanelPages $pages,
        private RelatedCells $urls,
        private Questions $questions,
        private WriteCards $cards,
    ) {}

    public function run(Arguments $asked, Approval $approval): ToolReply
    {
        try {
            return match (true) {
                $asked->has('relationship') => $this->ofRelation($asked, $approval),
                $asked->has('record') => throw ToolError::invalidArguments('`record` names the record whose `relationship` changes: send both, or neither.'),
                $asked->has('resource') => $this->ofResource($asked, $approval),
                default => $this->ofPanel($asked, $approval),
            };
        } catch (StaleVersion) {
            throw new ToolError('stale', 'Someone saved the record after the version that you sent, so nothing ran. Read it again, then run the action with its current version if it should still run.');
        } catch (NothingToRunOn $nothing) {
            throw $nothing->isEmpty ? new ToolError('empty', $nothing->getMessage()) : ToolError::invalidArguments("`{$asked->required('action')}` ".match ($nothing->kind) {
                ActionKind::Bulk => 'runs on a selection of records: send their keys in `keys`, or a `selection`.',
                ActionKind::Record => 'runs on one record at a time: send its key in `keys`.',
                default => 'runs on no record: send it without `keys` or `selection`.',
            });
        } catch (ValidationException $invalid) {
            throw ToolError::ofInput($invalid, 'input');
        }
    }

    private function ofResource(Arguments $asked, Approval $approval): ToolReply
    {
        if ($asked->has('selection') && $asked->has('keys')) {
            throw ToolError::invalidArguments('Send the records in `keys` or in `selection`, not both.');
        }
        [$slug, $name] = [$asked->required('resource'), $asked->required('action')];
        try {
            $at = $this->reach->target($asked, ProgramOperation::Run);
        } catch (InsufficientScope $lacking) {
            // A wider token changes nothing for a call that wouldn't run.
            throw $this->mayRun($asked, $slug, $name) ? $lacking : ToolError::unknownResource($slug);
        }
        $action = $this->actions->opened($at)[$name] ?? throw new ToolError('not_found', "No action `{$name}` of `{$slug}` is open to you.".Offered::names('actions', array_keys($this->reach->actions($at))));
        $isApproved = ! $approval->isMissing($this->reach->confirms($at->resource, $action));
        $shown = $approval->ofEveryWrite ? new ShownRun : null;
        $input = fn (): array => $this->input($at, $action, $asked->map('input'));
        $ready = $this->actions->ready(
            $at,
            $name,
            fn (): Selection => $asked->has('selection') ? Selection::of($asked->map('selection')) : new Selection($asked->keys(), isSent: $asked->has('keys')),
            $input,
            fn (string $key): string => self::version($action, $asked, $key),
            $shown,
        );
        if ($asked->has('selection') && ! in_array($action->kind, [ActionKind::Bulk, ActionKind::Record], true)) {
            throw NothingToRunOn::misdirected($action->kind);
        }
        $record = $action->kind === ActionKind::Record ? $this->records->find($at, $ready->keys[0]) : null;
        $title = $record === null ? null : $this->records->title($at, $record);
        if ($isApproved) {
            return $this->reply($at, $ready, $this->schema->one($at->resource, $action)->label, $title, $shown);
        }
        $ready->check();
        $label = $this->schema->one($at->resource, $action)->label;
        if ($approval->ofEveryWrite) {
            $keys = $action->kind === ActionKind::Bulk ? $this->cards->runnable($at, $action, $ready->keys) : $ready->keys;
            $writes = $this->cards->ofRun($at, $action, $label, $keys, $input());

            return ToolReply::asks(new Proposal($writes->summary, null, $keys, writes: $writes));
        }

        return ToolReply::asks(match ($action->kind) {
            ActionKind::Bulk => new Proposal($this->questions->records($at->resource, $at->grants(ProgramOperation::View) ? $at : null, $label, $ready->keys), $this->pages->ofRun($at, $ready), $ready->keys),
            default => $record === null
                ? new Proposal($this->questions->run($label), $this->pages->ofRun($at, $ready), [])
                : new Proposal($this->questions->record($label, $title), $this->pages->ofRecord($at, $name, $record, $ready->versions[$ready->keys[0]] ?? null), $ready->keys),
        });
    }

    private function mayRun(Arguments $asked, string $slug, string $name): bool
    {
        $action = $this->actions->opened($this->reach->resources()[$slug])[$name] ?? null;
        $namesRecords = $asked->has('selection') || $asked->keys() !== [];

        return $action !== null && $namesRecords === in_array($action->kind, [ActionKind::Bulk, ActionKind::Record], true);
    }

    private function ofPanel(Arguments $asked, Approval $approval): ToolReply
    {
        $name = $asked->required('action');
        [$page, $action] = $this->reach->openedOfPanel()[$name] ?? throw $this->unknownOfPanel($name);
        if (array_intersect(['parent', 'keys', 'selection', 'version', 'versions'], $asked->names()) !== []) {
            throw ToolError::invalidArguments("`{$name}` is an action of the admin panel, which runs on no record: send it without `parent`, `keys`, `selection` or versions.");
        }
        if (! $this->reach->program->grant->covers(AiScope::Actions, null)) {
            throw new InsufficientScope(AiScope::Actions->value);
        }
        $isApproved = ! $approval->isMissing($this->reach->confirms($page, $action));
        $ready = $this->actions->readyOfPanel($this->reach->program, $this->reach->panelActions, $name, fn (): array => $asked->map('input'));
        $label = $this->schema->one($page, $action)->label;
        if ($isApproved) {
            return $this->reply(null, $ready, $label);
        }
        $ready->check();
        $writes = $approval->ofEveryWrite ? $this->cards->ofPanel($page, $action, $label, $asked->map('input')) : null;

        return ToolReply::asks(new Proposal($this->questions->run($label), $this->pages->ofPage($page, $name), [], writes: $writes));
    }

    /** A call that leaves the resource out hears which has the action. */
    private function unknownOfPanel(string $name): ToolError
    {
        $slugs = array_keys(array_filter($this->reach->resources(), fn (Exposed $at): bool => isset($this->reach->actions($at)[$name])));

        return $slugs === []
            ? new ToolError('not_found', "No action `{$name}` of the admin panel is open to you.".Offered::names('actions', array_keys($this->reach->panelActions())))
            : ToolError::invalidArguments("`{$name}` is an action of `".implode('`, `', $slugs).'`: name the resource in `resource`.');
    }

    private function ofRelation(Arguments $asked, Approval $approval): ToolReply
    {
        if (! $asked->has('resource') || ! $asked->has('record')) {
            throw ToolError::invalidArguments('A relationship\'s action names its `resource`, the `relationship` and the `record` whose relation changes.');
        }
        if (array_intersect(['selection', 'version', 'versions'], $asked->names()) !== []) {
            throw ToolError::invalidArguments('A relationship\'s action takes the related records in `keys`, without `selection` or versions.');
        }
        $keys = $asked->keys();
        if ($keys === []) {
            throw $asked->has('keys') ? NothingToRunOn::nothingSelected(null) : ToolError::invalidArguments('Name the related records in `keys`.');
        }
        $at = $this->reach->target($asked, ProgramOperation::Relate);
        [$slug, $relation, $name] = [$at->resource->slug(), $asked->required('relationship'), $asked->required('action')];
        if (! in_array($relation, $this->relations->opened($at), true)) {
            throw new ToolError('not_found', "No relationship `{$relation}` of `{$slug}` is open to you.".Offered::names('relationships', array_map(fn (RegisteredManager $manager): string => $manager->name, $this->reach->relations($at))));
        }
        $managed = $this->relations->bound($at, $asked->required('record'), $relation);
        $open = $this->relations->actions($managed);
        $action = $open[$name] ?? throw new ToolError('not_found', "The relationship `{$relation}` of `{$slug}` doesn't run `{$name}`.".Offered::names('actions', array_keys($open)));
        $links = ProgramRelations::links($action);
        if ($approval->isMissing(! $links)) {
            $question = $links ? $this->links($managed, $action, $keys, $asked->map('input')) : $this->unlinks($at, $managed, $action, $keys);

            return ToolReply::asks(new Proposal($question, null, $keys, writes: $approval->ofEveryWrite ? $this->relates($at, $managed, $action, $keys, $asked->map('input')) : null));
        }
        if ($links) {
            $this->relations->link($managed, $keys, $asked->map('input'));

            return $this->ran($slug, $managed->related, $name, new ActionRunResult(null, array_map(fn (string $key): RecordOutcome => new RecordOutcome($key, Outcome::Succeeded), $keys)), $this->schema->one($managed, $action)->label);
        }

        return $this->ran($slug, $managed->related, $name, new ActionRunResult(null, $this->relations->unlink($managed, $keys)), $this->schema->one($managed, $action)->label);
    }

    /**
     * @param  list<string>  $keys
     * @param  array<string, mixed>  $input
     */
    private function links(ManagedResource $managed, BoundAction $action, array $keys, array $input): string
    {
        $this->relations->checkLink($managed, $keys, $input);

        return $this->questions->records($managed, null, $this->schema->one($managed, $action)->label, $keys);
    }

    /**
     * @param  list<string>  $keys
     * @param  array<string, mixed>  $input
     */
    private function relates(Exposed $at, ManagedResource $managed, BoundAction $action, array $keys, array $input): Writes
    {
        return $this->cards->ofRelation($this->reach->at($managed->related), $managed, $action, $this->schema->one($managed, $action)->label, $keys, $this->place($at, $managed), $input);
    }

    /** Whose relation changes. */
    private function place(Exposed $at, ManagedResource $managed): string
    {
        $owner = Str::ucfirst($at->resource->modelLabel()).' '.Questions::quoted($this->records->title($at, $managed->owner));

        return " ({$owner}, {$managed->registered->tab()->label})";
    }

    /** @param list<string> $keys */
    private function unlinks(Exposed $at, ManagedResource $managed, BoundAction $action, array $keys): string
    {
        ProgramRelations::checkCount($managed, $keys);
        foreach ($keys as $key) {
            if (! RecordQuery::ofRoute($managed, $key)->exists()) {
                throw new ToolError('not_found', "The `{$managed->registered->name}` of the record hold no record `{$key}`: send the keys of linked records alone.");
            }
        }
        $related = $this->reach->at($managed->related);
        // Who reads the record reads the titles of what it relates to, but none of a resource that is closed to AI clients.
        $isNamed = $at->grants(ProgramOperation::View) && $related->access->opens(ProgramOperation::View);

        return $this->questions->records($managed, $isNamed ? $related : null, $this->schema->one($managed, $action)->label, $keys, $this->place($at, $managed));
    }

    /**
     * What the action's own tool turns the call's input into, or the modal's fields as they were sent.
     *
     * @param  array<string, mixed>  $sent
     * @return array<string, mixed>
     */
    private function input(Exposed $at, BoundAction $action, array $sent): array
    {
        $input = $at->access instanceof AiAccess ? $at->access->toolOf($action)?->input : null;

        return $input === null ? $sent : array_filter(ProgramRecords::ofInput($input, $sent), fn (mixed $value): bool => $value !== null);
    }

    private static function version(BoundAction $action, Arguments $asked, string $key): string
    {
        if ($action->kind === ActionKind::Record) {
            return $asked->text('version') ?? throw ToolError::invalidArguments('This action requires the record\'s `version`, as get-record gave it.');
        }
        $version = $asked->map('versions')[$key] ?? null;

        return is_int($version) || is_string($version) ? (string) $version : throw ToolError::invalidArguments("This action requires the `versions` of its records, as list-records and get-record give them, and has none for {$key}.");
    }

    private function reply(?Exposed $at, ReadyRun $ready, string $label, ?string $title = null, ?ShownRun $shown = null): ToolReply
    {
        $slug = $at?->resource->slug();
        $name = $ready->action->name;
        $ran = $ready->run();
        if (is_string($ran)) {
            return ToolReply::of("the queued run of `{$name}`", ['resource' => $slug, 'action' => $name, 'queued' => true, 'run' => $ran, 'label' => $label, 'records' => count($ready->keys)], $ran, $label);
        }

        return $this->ran($slug, $at?->resource, $name, $title === null ? $ran : new ActionRunResult($ran->data, array_map(fn (RecordOutcome $one): RecordOutcome => new RecordOutcome($one->key, $one->outcome, $one->reason, $title), $ran->records)), $label, $shown);
    }

    /** @param \Halogen\Resource<Model>|null $of The resource of the records that it ran on. */
    private function ran(?string $slug, ?Resource $of, string $name, ActionRunResult $ran, string $label, ?ShownRun $shown = null): ToolReply
    {
        $urls = $of === null ? [] : $this->urls->pages($of, array_map(fn (RecordOutcome $one): string => $one->key, $ran->records));

        return ToolReply::of("what the action `{$name}` did", [
            'resource' => $slug,
            'action' => $name,
            'outcomes' => array_map(fn (RecordOutcome $one): array => [...(array) ShownComponents::cut($one), 'url' => $urls[$one->key] ?? null], $ran->records),
            'data' => ShownComponents::cut($ran->data),
        ], label: $label, shown: $shown);
    }
}
