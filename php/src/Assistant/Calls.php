<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Closure;
use Halogen\Ai\Tools\Approval;
use Halogen\Ai\Tools\Proposal;
use Halogen\Ai\Tools\Tool;
use Halogen\Ai\Tools\Toolbox;
use Halogen\Ai\Tools\ToolError;
use Halogen\Ai\Tools\ToolReply;
use Halogen\Assistant\Model\ModelTool;
use Halogen\Events\AuthorizationDenied;
use Halogen\Http\Catalog;
use Halogen\Http\Undos;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Records\InsufficientScope;
use Halogen\Schema\Absent;
use Halogen\Schema\ProposalRecord;
use Halogen\Schema\SharedContextLabel;
use Halogen\Schema\ToolSummary;
use Halogen\Schema\ToolUndo;
use Halogen\Screens\ScreenTool;
use Halogen\Support\Dispatch;
use Halogen\Support\Offered;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Str;
use LogicException;
use stdClass;
use Throwable;

/**
 * The calls of an answer: the panel's own tools, as the user, and what the user's message shares. A write that the model
 * calls for never runs on its word: it is checked, frozen and shown, and the user answers.
 *
 * @internal
 */
final readonly class Calls
{
    public const string SHARED_CONTEXT = 'get-shared-context';

    public const string SUGGEST_EDITS = 'suggest-edits';

    private const int PROPOSAL_MINUTES = 60;

    private const int SHOWN_RECORDS = 10;

    private const int SHARED_KEYS = 20;

    private const int SENT_CHARACTERS = 1000;

    /** @param list<SharedItem> $shared */
    public function __construct(private Toolbox $toolbox, private PanelDefinition $panel, private PanelResources $resources, private ScreenTool $screens, private string $path, private array $shared) {}

    /** @return list<ModelTool> In a fixed order, which a provider's prompt cache holds. */
    public function tools(): array
    {
        $tools = array_map(fn (array $offered): ModelTool => new ModelTool($offered[0]->value, $offered[0]->description(), $offered[0]->input($offered[1])), $this->toolbox->offered());
        $tools[] = $this->screens->definition();
        if ($this->shared !== []) {
            $tools[] = new ModelTool(
                self::SHARED_CONTEXT,
                'Reads what the user shared with their message, as they may see it: a record, a list as they filtered it, the records they selected, or the form they are editing with its unsaved values. Call it before you answer about what they shared.',
                ['type' => 'object', 'properties' => new stdClass, 'additionalProperties' => false],
            );
        }
        if ($this->form() !== null) {
            $tools[] = new ModelTool(
                self::SUGGEST_EDITS,
                'Suggests values for fields of the form that the user shared, which they accept into the form or dismiss: nothing is saved until they save the form. Name each field once, by its name, or an item\'s field by its path, such as `chapters.2.title`. Each value is checked as the form\'s input.',
                [
                    'type' => 'object',
                    'properties' => ['suggestions' => [
                        'type' => 'array',
                        'minItems' => 1,
                        'items' => ['type' => 'object', 'properties' => ['field' => ['type' => 'string'], 'value' => new stdClass], 'required' => ['field', 'value'], 'additionalProperties' => false],
                    ]],
                    'required' => ['suggestions'],
                    'additionalProperties' => false,
                ],
            );
        }

        return $tools;
    }

    /** Whether one of the tools changes something. */
    public function writes(): bool
    {
        return $this->form() !== null || array_any($this->toolbox->offered(), fn (array $offered): bool => $offered[0]->writes());
    }

    /** The resources that the user reaches, one line each. */
    public function index(): string
    {
        $lines = [];
        foreach ($this->toolbox->reached() as $slug => $at) {
            $description = $at->access->description;
            $lines[] = "- `{$slug}`: {$at->resource->pluralModelLabel()}".($description === null ? '' : ". {$description}");
        }

        return implode("\n", $lines);
    }

    /**
     * What a call does, in the user's words. Null for one of nothing that they know.
     *
     * @param  array<string, mixed>  $arguments
     */
    public function title(string $name, array $arguments): ?string
    {
        $catalog = Catalog::current();
        $arguments = Fields::of($arguments);
        $tool = Tool::tryFrom($name);

        return match (true) {
            $name === self::SHARED_CONTEXT => $catalog->message('assistant.calls.get_shared_context'),
            $name === self::SUGGEST_EDITS => $catalog->message('assistant.calls.suggest_edits'),
            $name === ScreenTool::NAME => $catalog->message('assistant.calls.show_screen'),
            $tool === null => null,
            $tool === Tool::DescribeResources => $catalog->message('assistant.calls.describe_resources'),
            $tool === Tool::SearchRecords => $catalog->message('assistant.calls.search_records', ['query' => $arguments->text('query')]),
            $tool === Tool::RunAction => $catalog->message('assistant.calls.run_action', ['action' => $this->actionLabel($arguments)]),
            default => ($label = $this->plural($arguments->text('resource'))) === null ? null : $catalog->message('assistant.calls.'.Str::snake(Str::camel($tool->value)), ['resource' => $label]),
        };
    }

    /**
     * @param  mixed  $sent  The arguments as the model wrote them.
     * @param  bool  $isApproved  Whether the user approved this very call.
     */
    public function call(string $id, string $name, mixed $sent, bool $isApproved = false): CallOutcome
    {
        if (! is_array($sent) || $sent !== [] && array_is_list($sent)) {
            $written = is_string($sent) ? $sent : (string) json_encode($sent, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES);

            return $this->failed($id, $name, new ToolError('invalid', 'The arguments must be a JSON object.', ['arguments' => mb_substr($written, 0, self::SENT_CHARACTERS)]));
        }
        /** @var array<string, mixed> $sent */
        try {
            if ($name === self::SHARED_CONTEXT && $this->shared !== []) {
                return CallOutcome::ran($this->result($id, $name, $this->sharedContext()), new ToolSummary(Catalog::current()->message('assistant.did.shared')));
            }
            $form = $this->form();
            if ($name === self::SUGGEST_EDITS && $form !== null) {
                $suggestions = $this->toolbox->forms()->suggest($form->resource(), $form->key(), $form->parent(), $form->values(), self::suggested($sent));

                return CallOutcome::ran($this->result($id, $name, $suggestions), $suggestions);
            }
            if ($name === ScreenTool::NAME) {
                // The model reads the screen's figures, and the user its records.
                [$figures, $screen] = $this->toolbox->telling($name, null, fn (): array => $this->screens->show($id, $sent), fn (): int => 0);

                return CallOutcome::ran($this->result($id, $name, $figures), $screen);
            }
            $tool = Tool::tryFrom($name) ?? throw new ToolError('not_found', "No tool `{$name}` is open to you.".Offered::names('tools', array_map(fn (ModelTool $offered): string => $offered->name(), $this->tools())));
            $reply = $this->toolbox->call($tool, $sent, Approval::ofEveryWrite($isApproved));

            return $reply->proposal === null ? $this->ran($id, $tool, $sent, $reply) : $this->asks($id, $tool, $sent, $reply->proposal);
        } catch (Throwable $failure) {
            return $this->failed($id, $name, $this->error($failure));
        }
    }

    public function label(SharedItem $shared): SharedContextLabel
    {
        if ($shared->type === 'screen') {
            return new SharedContextLabel(Catalog::current()->message('assistant.shared.screen'), $this->panel->keepsScreens ? $this->resources->route('screens.show', ['screen' => $shared->screen()]) : Absent::Property);
        }
        $slug = $shared->resource();
        $key = $shared->key();
        if ($key !== null) {
            [$title, $url] = $this->toolbox->named($slug, $key);

            return new SharedContextLabel($title, $url ?? Absent::Property);
        }
        $at = $this->toolbox->resource($slug);
        $plural = $at?->resource->pluralModelLabel() ?? $slug;
        $keys = $shared->type === 'selection' ? $shared->selected() : null;

        return match ($shared->type) {
            'form' => new SharedContextLabel(Catalog::current()->message('assistant.shared.new', ['resource' => $at?->resource->modelLabel() ?? $slug])),
            'list' => new SharedContextLabel($plural, $at === null || ! $at->resource->hasPages() || $at->resource->parentResource() !== null ? Absent::Property : $this->resources->url($at->resource, 'index', isAbsolute: true).($shared->query() === '' ? '' : "?{$shared->query()}")),
            default => new SharedContextLabel($keys === null ? $plural : "{$plural} · ".count($keys)),
        };
    }

    private function form(): ?SharedItem
    {
        return array_find($this->shared, fn (SharedItem $shared): bool => $shared->type === 'form');
    }

    /**
     * @param  array<string, mixed>  $sent
     * @return array<string, mixed>
     */
    private static function suggested(array $sent): array
    {
        $suggested = [];
        $all = $sent['suggestions'] ?? null;
        if (! is_array($all) || $all === [] || array_diff(array_keys($sent), ['suggestions']) !== []) {
            throw ToolError::invalidArguments('`suggestions` is a list of a `field` with its `value` each.');
        }
        foreach ($all as $one) {
            if (! is_array($one) || ! is_string($one['field'] ?? null) || ! array_key_exists('value', $one) || count($one) !== 2) {
                throw ToolError::invalidArguments('`suggestions` is a list of a `field` with its `value` each.');
            }
            if (array_key_exists($one['field'], $suggested)) {
                throw new ToolError('invalid', 'Suggest each field once.');
            }
            $suggested[$one['field']] = $one['value'];
        }

        return $suggested;
    }

    /** @param array<string, mixed> $sent */
    private function ran(string $id, Tool $tool, array $sent, ToolReply $reply): CallOutcome
    {
        // As the model reads it.
        $value = Fields::of(json_decode(self::json($reply->value), associative: true));
        $records = $this->recordsOf($value);
        $shown = $reply->shown;

        return CallOutcome::ran($this->result($id, $tool->value, $reply->value), new ToolSummary(
            $this->did($tool, Fields::of($sent), $value, $reply->label),
            $shown?->toast?->toSchema() ?? Absent::Property,
            $records ?: Absent::Property,
            $shown?->undo === null ? Absent::Property : new ToolUndo($shown->undo, Undos::endsAt()->toImmutable()->utc()->toIso8601ZuluString()),
        ));
    }

    /** @param array<string, mixed> $sent */
    private function asks(string $id, Tool $tool, array $sent, Proposal $proposal): CallOutcome
    {
        $writes = $proposal->writes ?? throw new LogicException('A write that the assistant asks about shows what it writes.');
        $expiresAt = Date::now()->addMinutes(self::PROPOSAL_MINUTES)->toImmutable()->utc()->toIso8601ZuluString();

        return CallOutcome::asks(new FrozenCall((string) Str::ulid(), $id, $tool->value, $proposal->hold($sent), $expiresAt), $writes->toSchema($expiresAt));
    }

    private function failed(string $id, string $name, ToolError $error): CallOutcome
    {
        return CallOutcome::failed(new CallResult($id, $name, self::json($error->toArray()), true), $error->getMessage());
    }

    /** What the model hears of a failure: nothing of one of the application's own. */
    private function error(Throwable $failure): ToolError
    {
        $error = $failure instanceof InsufficientScope ? new ToolError('forbidden', "The user may not do this: it takes `{$failure->scope}`.") : ToolError::of($failure);
        if ($error === null) {
            report($failure);

            return new ToolError('failed', 'The call failed on the server. Tell the user, and don\'t retry it.');
        }
        if ($error->error === 'forbidden') {
            $actor = Auth::id();
            Dispatch::event(new AuthorizationDenied($this->panel->id, $actor, 'POST', $this->path));
        }

        return $error;
    }

    private function result(string $id, string $name, mixed $value): CallResult
    {
        return new CallResult($id, $name, self::json($value));
    }

    private static function json(mixed $value): string
    {
        return json_encode($value, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION | JSON_INVALID_UTF8_SUBSTITUTE);
    }

    /** @return list<ProposalRecord> The first of those that an answer names, each with the page that the user may open. */
    private function recordsOf(Fields $value): array
    {
        $slug = $value->textOr('resource');
        $named = match (true) {
            is_array($value->values['records'] ?? null) => $value->list('records'),
            isset($value->values['results']) => $value->list('results'),
            isset($value->values['outcomes']) => $value->list('outcomes'),
            isset($value->values['key']) && ! isset($value->values['deleted']) => [$value->values],
            default => [],
        };
        $records = [];
        foreach (array_slice($named, 0, self::SHOWN_RECORDS) as $record) {
            $record = Fields::of($record);
            $key = $record->text('key');
            $of = $record->textOr('resource') ?? $slug;
            $title = $record->textOr('title');
            $url = $record->textOr('url');
            if ($title === null && $of !== null) {
                [$title, $url] = $this->toolbox->named($of, $key);
            }
            $records[] = new ProposalRecord($title ?? $key, url: $url ?? Absent::Property);
        }

        return $records;
    }

    private function did(Tool $tool, Fields $sent, Fields $value, string $label): string
    {
        $catalog = Catalog::current();
        $title = $value->textOr('title') ?? $value->text('key');
        $action = $label === '' ? $this->actionLabel($sent) : $label;

        return match ($tool) {
            Tool::DescribeResources => $catalog->message('assistant.did.described'),
            Tool::ListRecords => $catalog->choice('assistant.did.listed', $count = count($value->list('records')), ['label' => ($count === 1 ? $this->toolbox->resource($sent->text('resource'))?->resource->modelLabel() : $this->plural($sent->text('resource'))) ?? '']),
            Tool::SearchRecords => $catalog->choice('assistant.did.found', count($value->list('results')), ['query' => $sent->text('query')]),
            Tool::GetRecord => $catalog->message('assistant.did.got', ['title' => $title]),
            Tool::CreateRecord => $catalog->message('assistant.did.created', ['title' => $title]),
            Tool::UpdateRecord => $catalog->message('assistant.did.updated', ['title' => $title]),
            Tool::DeleteRecord => $catalog->message('assistant.did.deleted', ['title' => $label === '' ? $title : $label]),
            Tool::RunAction => $catalog->message($value->flag('queued') ? 'assistant.did.queued' : 'assistant.did.ran', ['action' => $action]),
        };
    }

    private function plural(string $slug): ?string
    {
        return $this->toolbox->resource($slug)?->resource->pluralModelLabel();
    }

    private function actionLabel(Fields $sent): string
    {
        return $this->toolbox->actionLabel($sent->textOr('resource'), $sent->text('action')) ?? $sent->text('action');
    }

    /** @return array{shared: list<array{shared: array<string, mixed>, read: mixed}>} */
    private function sharedContext(): array
    {
        return ['shared' => array_map(fn (SharedItem $shared): array => ['shared' => $shared->identity(), 'read' => $this->readShared($shared)], $this->shared)];
    }

    private function readShared(SharedItem $shared): mixed
    {
        $at = ['resource' => $shared->resource(), ...($shared->parent() === null ? [] : ['parent' => $shared->parent()])];
        $keys = $shared->type === 'selection' ? $shared->selected() : null;

        return match (true) {
            $shared->type === 'screen' => (new ToolError('unsupported', 'A shared screen can\'t be read in this conversation.'))->toArray(),
            $shared->type === 'form' => $this->reading(fn (): array => ['values' => (object) $this->toolbox->forms()->values($shared->resource(), $shared->key(), $shared->parent(), $shared->values())]),
            $shared->type === 'record' => $this->reads(Tool::GetRecord, [...$at, 'key' => $shared->key()]),
            $keys !== null => ['records' => array_map(fn (string $key): mixed => $this->reads(Tool::GetRecord, [...$at, 'key' => $key]), array_slice($keys, 0, self::SHARED_KEYS)), 'count' => count($keys)],
            default => $this->reads(Tool::ListRecords, [...$at, ...$shared->tableState()]),
        };
    }

    /** @param array<string, mixed> $arguments */
    private function reads(Tool $tool, array $arguments): mixed
    {
        return $this->reading(fn (): mixed => $this->toolbox->call($tool, $arguments, Approval::ofEveryWrite(false))->value);
    }

    /** @param Closure(): mixed $read */
    private function reading(Closure $read): mixed
    {
        try {
            return $read();
        } catch (Throwable $failure) {
            return $this->error($failure)->toArray();
        }
    }
}
