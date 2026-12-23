<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Closure;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Ai\AiAccess;
use Halogen\Ai\ProgramOperation;
use Halogen\Ai\Server;
use Halogen\Http\ActionSchema;
use Halogen\Http\RecordQuery;
use Halogen\Records\Exposed;
use Halogen\Records\InsufficientScope;
use Halogen\Records\NothingToRunOn;
use Halogen\Records\ProgramActions;
use Halogen\Records\ProgramRecords;
use Halogen\Records\ProgramRelations;
use Halogen\Records\ReadyRun;
use Halogen\Records\Selection;
use Halogen\Records\StaleVersion;
use Halogen\Relations\ManagedResource;
use Halogen\Schema\ActionRunResult;
use Halogen\Schema\AiScope;
use Halogen\Schema\Outcome;
use Halogen\Schema\RecordOutcome;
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
        private Questions $questions,
    ) {}

    /** @param Closure(): bool $approved Whether the user said yes to the call. */
    public function run(Arguments $asked, Closure $approved): ToolReply
    {
        try {
            return match (true) {
                $asked->has('relationship') => $this->ofRelation($asked, $approved),
                $asked->has('record') => throw ToolError::invalidArguments('`record` names the record whose `relationship` changes: send both, or neither.'),
                $asked->has('resource') => $this->ofResource($asked, $approved),
                default => $this->ofPanel($asked, $approved),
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

    /** @param Closure(): bool $approved */
    private function ofResource(Arguments $asked, Closure $approved): ToolReply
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
        $action = $this->actions->opened($at)[$name] ?? throw new ToolError('not_found', "No action `{$name}` of `{$slug}` is open to you: describe-resources lists those that are.");
        $isApproved = ! $this->reach->confirms($at->resource, $action) || $approved();
        $ready = $this->actions->ready(
            $at,
            $name,
            fn (): Selection => $asked->has('selection') ? Selection::of($asked->map('selection')) : new Selection($asked->keys(), isSent: $asked->has('keys')),
            fn (): array => $this->input($at, $action, $asked->map('input')),
            fn (string $key): string => self::version($action, $asked, $key),
        );
        $record = $action->kind === ActionKind::Record ? $this->records->find($at, $ready->keys[0]) : null;
        $title = $record === null ? null : $this->records->title($at, $record);
        if ($isApproved) {
            return $this->reply($slug, $ready, $this->schema->one($at->resource, $action)->label, $title);
        }
        $ready->check();
        $label = $this->schema->one($at->resource, $action)->label;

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

    /** @param Closure(): bool $approved */
    private function ofPanel(Arguments $asked, Closure $approved): ToolReply
    {
        if (array_intersect(['parent', 'keys', 'selection', 'version', 'versions'], $asked->names()) !== []) {
            throw ToolError::invalidArguments('An action of the admin panel runs on no record: send it without `parent`, `keys`, `selection` or versions.');
        }
        $name = $asked->required('action');
        [$page, $action] = $this->actions->openedOfPanel(Server::Mcp)[$name] ?? throw new ToolError('not_found', "No action `{$name}` of the admin panel is open to you: describe-resources lists those that are.");
        if (! $this->reach->program->grant->covers(AiScope::Actions, null)) {
            throw new InsufficientScope(AiScope::Actions->value);
        }
        $isApproved = ! $this->reach->confirms($page, $action) || $approved();
        $ready = $this->actions->readyOfPanel($this->reach->program, Server::Mcp, $name, fn (): array => $asked->map('input'));
        $label = $this->schema->one($page, $action)->label;
        if ($isApproved) {
            return $this->reply(null, $ready, $label);
        }
        $ready->check();

        return ToolReply::asks(new Proposal($this->questions->run($label), $this->pages->ofPage($page, $name), []));
    }

    /** @param Closure(): bool $approved */
    private function ofRelation(Arguments $asked, Closure $approved): ToolReply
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
        $unknown = new ToolError('not_found', "The relation `{$relation}` of `{$slug}` doesn't run `{$name}`: describe-resources lists the actions that it does.");
        if (! in_array($relation, $this->relations->opened($at), true)) {
            throw $unknown;
        }
        $managed = $this->relations->bound($at, $asked->required('record'), $relation);
        $action = $this->relations->actions($managed)[$name] ?? throw $unknown;
        if (ProgramRelations::links($action)) {
            $this->relations->link($managed, $keys, $asked->map('input'));

            return $this->ran($slug, $name, new ActionRunResult(null, array_map(fn (string $key): RecordOutcome => new RecordOutcome($key, Outcome::Succeeded), $keys)));
        }

        return $approved()
            ? $this->ran($slug, $name, new ActionRunResult(null, $this->relations->unlink($managed, $keys)))
            : ToolReply::asks(new Proposal($this->unlinks($at, $managed, $action, $keys), null, $keys));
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
        $owner = Str::ucfirst($at->resource->modelLabel()).' '.Questions::quoted($this->records->title($at, $managed->owner));
        $related = $this->reach->at($managed->related);
        // Who reads the record reads the titles of what it relates to, but none of a resource that is closed to AI clients.
        $isNamed = $at->grants(ProgramOperation::View) && $related->access->opens(ProgramOperation::View);

        return $this->questions->records($managed, $isNamed ? $related : null, $this->schema->one($managed, $action)->label, $keys, " ({$owner}, {$managed->registered->tab()->label})");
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

        return is_int($version) || is_string($version) ? (string) $version : throw ToolError::invalidArguments("This action requires the `versions` of its records, as get-record gave them, and has none for {$key}.");
    }

    private function reply(?string $slug, ReadyRun $ready, string $label, ?string $title = null): ToolReply
    {
        $name = $ready->action->name;
        $ran = $ready->run();
        if (is_string($ran)) {
            return ToolReply::of("the queued run of `{$name}`", ['resource' => $slug, 'action' => $name, 'queued' => true, 'run' => $ran, 'label' => $label, 'records' => count($ready->keys)], $ran, $label);
        }

        return $this->ran($slug, $name, $title === null ? $ran : new ActionRunResult($ran->data, array_map(fn (RecordOutcome $one): RecordOutcome => new RecordOutcome($one->key, $one->outcome, $one->reason, $title), $ran->records)));
    }

    private function ran(?string $slug, string $name, ActionRunResult $ran): ToolReply
    {
        return ToolReply::of("what the action `{$name}` did", [
            'resource' => $slug,
            'action' => $name,
            'outcomes' => array_map(ShownComponents::cut(...), $ran->records),
            'data' => ShownComponents::cut($ran->data),
        ]);
    }
}
