<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\Conversation as ConversationSchema;
use Halogen\Schema\ConversationMessage as MessageSchema;
use Halogen\Schema\ConversationMessageMetadata;
use Halogen\Schema\ConversationMessages;
use Halogen\Schema\ConversationPage;
use Halogen\Schema\ConversationPart;
use Halogen\Schema\Map;
use Halogen\Schema\MessageRole;
use Halogen\Schema\SharedContextLabel;
use Halogen\Schema\TextMessagePart;
use Halogen\Schema\TextState;
use Halogen\Schema\ToolCallRecord;
use Halogen\Schema\UndoneCall;
use Halogen\Schema\UndoneRun;
use Halogen\Screens\ScreenTool;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Str;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/**
 * The user's conversations in the panel, and in the tenant that it shows. Any other is as unknown as one that never was.
 *
 * @internal
 */
final readonly class Conversations
{
    private const int PAGE = 20;

    // The messages that a step sends again, and those that the page shows.
    private const int WINDOW = 40;

    private const int SHOWN = 1000;

    private const int TITLE = 80;

    // A run writes its row each second. One that is silent for this long, in seconds, died.
    private const int SILENCE = 30;

    public function __construct(private PanelDefinition $panel, private CurrentTenant $tenant) {}

    public function find(string $id): Conversation
    {
        return $this->own()->findOrFail($id);
    }

    public function page(?string $cursor): ConversationPage
    {
        $query = $this->own()->orderByDesc('last_message_at')->orderByDesc('id')->limit(self::PAGE + 1);
        if ($cursor !== null) {
            $last = $this->own()->find($cursor);
            if ($last === null) {
                return new ConversationPage([]);
            }
            $query->where(fn (Builder $older): Builder => $older
                ->where('last_message_at', '<', $last->last_message_at)
                ->orWhere(fn (Builder $same): Builder => $same->where('last_message_at', $last->last_message_at)->where('id', '<', $last->id)));
        }
        $found = $query->get();
        $shown = $found->take(self::PAGE);
        $open = ConversationMessage::query()->whereKey($shown->pluck('running_message_id')->filter()->all())->get(['id', 'status', 'updated_at'])->keyBy('id');

        return new ConversationPage(
            array_values($shown->map(fn (Conversation $conversation): ConversationSchema => self::toSchema($conversation, $open->get($conversation->running_message_id ?? '')))->all()),
            $found->count() > self::PAGE ? $shown->last()->id ?? Absent::Property : Absent::Property,
        );
    }

    public function messages(Conversation $conversation): ConversationMessages
    {
        $rows = $conversation->messages()->reorder()->orderByDesc('position')->limit(self::SHOWN)->get()->reverse();
        $messages = [];
        $undone = [];
        foreach ($rows as $row) {
            $steps = Steps::read($row->steps);
            if ($row->role === ConversationMessage::USER) {
                $undone = $steps->undone;
                $messages[] = new MessageSchema($row->id, self::ofUser($row, $steps->labels), $row->shownParts(), MessageRole::User);

                continue;
            }
            $messages[] = new MessageSchema($row->id, self::metadata($row, self::statusOf($row)), array_map(fn (ConversationPart $part): ConversationPart => UndoneCalls::settled($part, $undone), $row->shownParts()), MessageRole::Assistant);
        }

        return new ConversationMessages(self::toSchema($conversation, $rows->firstWhere('id', $conversation->running_message_id)), $messages);
    }

    public function rename(Conversation $conversation, string $title): ConversationSchema
    {
        $conversation->update(['title' => $title]);

        return self::toSchema($conversation, $this->open($conversation));
    }

    /** The answer that runs or waits for the user. */
    public function open(Conversation $conversation): ?ConversationMessage
    {
        return $conversation->running_message_id === null ? null : $conversation->messages()->find($conversation->running_message_id);
    }

    /** What the provider received of a call, while the conversation keeps it. */
    public function call(Conversation $conversation, string $id): ToolCallRecord
    {
        $steps = $this->stepsOf($conversation, $id);
        $results = $steps->allResults();
        foreach ($steps->turns as $turn) {
            foreach ($turn->calls as $call) {
                if ($call->id === $id) {
                    $result = array_find($results, fn (CallResult $result): bool => $result->id === $id);

                    return new ToolCallRecord(new Map($call->arguments), $result === null ? null : json_decode($result->output), $call->name);
                }
            }
        }
        abort(404);
    }

    /**
     * The screen that a call showed the user, as the model wrote it. An earlier answer's calls keep theirs, and one that was
     * refused showed none.
     *
     * @return array<string, mixed>
     */
    public function screen(Conversation $conversation, string $id): array
    {
        $steps = $this->stepsOf($conversation, $id);
        $call = array_find(array_merge([], ...array_map(fn (Turn $turn): array => $turn->calls, $steps->turns)), fn (ToolTurn $call): bool => $call->id === $id && $call->name === ScreenTool::NAME);
        $result = array_find($steps->allResults(), fn (CallResult $result): bool => $result->id === $id);

        return $call === null || $result === null || $result->hasFailed ? abort(404) : $call->arguments;
    }

    private function stepsOf(Conversation $conversation, string $call): Steps
    {
        [, $position] = explode('-', $call) + [1 => ''];

        return Steps::read($conversation->messages()->where('position', ctype_digit($position) ? (int) $position : -1)->firstOrFail()->steps);
    }

    /**
     * Adds the user's message and the answer that is about to run, to a new conversation or to one that takes a message.
     *
     * @param  list<SharedItem>  $shared
     * @param  list<SharedContextLabel>  $labels
     * @return array{ConversationMessage, ConversationMessage} The message and its answer.
     *
     * @throws ConflictHttpException
     */
    public function ask(?Conversation $conversation, Authenticatable $user, string $text, string $prompt, array $shared, array $labels): array
    {
        return (new Conversation)->getConnection()->transaction(function () use ($conversation, $user, $text, $prompt, $shared, $labels): array {
            $answer = strtolower((string) Str::ulid());
            if ($conversation === null) {
                $position = 0;
                $told = [];
                $conversation = Conversation::query()->create(['panel' => $this->place(), 'user_id' => $user->getAuthIdentifier(), 'title' => self::titled($text), 'running_message_id' => $answer, 'last_message_at' => Date::now()]);
            } else {
                $this->claim($conversation, $answer);
                $position = ($conversation->messages()->reorder()->orderByDesc('position')->first()->position ?? -1) + 1;
                [$note, $told] = UndoneCalls::note(array_values($conversation->messages()->reorder()->orderByDesc('position')->limit(self::WINDOW)->get()->reverse()->all()));
                $prompt = $note === '' ? $prompt : str_replace("\n</context>", " {$note}\n</context>", $prompt);
            }
            $steps = new Steps;
            [$steps->turns, $steps->shared, $steps->labels, $steps->told] = [[Turn::ofUser($prompt)], array_map(fn (SharedItem $one): array => $one->sent, $shared), $labels, $told];
            $rows = [];
            foreach ([
                ['role' => ConversationMessage::USER, 'status' => AnswerStatus::Completed, 'parts' => StoredParts::write([new TextMessagePart($text, TextState::Done)]), 'steps' => $steps->toArray()],
                ['id' => $answer, 'role' => ConversationMessage::ASSISTANT, 'status' => AnswerStatus::Running, 'parts' => '[]', 'steps' => []],
            ] as $at => $values) {
                $rows[] = $conversation->messages()->create(['position' => $position + $at, 'input_tokens' => 0, 'output_tokens' => 0, ...$values]);
            }

            return [$rows[0], $rows[1]];
        });
    }

    /** Has the answer run again with the proposals that were read, once: of two approvals at the same time, one alone. */
    public function resume(ConversationMessage $answer): void
    {
        $answer->writeAsRead(AnswerStatus::AwaitingApproval, ['status' => AnswerStatus::Running]) || throw new ConflictHttpException;
    }

    public function questionOf(ConversationMessage $answer): ConversationMessage
    {
        return ConversationMessage::query()->where('conversation_id', $answer->conversation_id)->where('position', $answer->position - 1)->firstOrFail();
    }

    /** @return list<Steps> What came before the answer, oldest first. */
    public function before(ConversationMessage $answer): array
    {
        $rows = ConversationMessage::query()->where('conversation_id', $answer->conversation_id)->where('position', '<', $answer->position)
            ->orderByDesc('position')->limit(self::WINDOW)->get(['id', 'steps'])->reverse();

        return array_values($rows->map(function (ConversationMessage $row): Steps {
            $steps = Steps::read($row->steps);
            $steps->settle();

            return $steps;
        })->all());
    }

    /** Ends the answer that runs, wherever it does. */
    public function stop(Conversation $conversation): void
    {
        $answer = $this->open($conversation);
        if ($answer !== null && $answer->writeWhile(AnswerStatus::Running, ['status' => AnswerStatus::Stopped])) {
            $this->release($answer);
        }
    }

    public function delete(Conversation $conversation): void
    {
        $this->stop($conversation);
        $conversation->getConnection()->transaction(function () use ($conversation): void {
            // SQLite may leave the foreign keys alone.
            $conversation->messages()->delete();
            $conversation->delete();
        });
    }

    /** Deletes those of the panel, in every tenant, whose last message is older than the days. */
    public static function prune(PanelDefinition $panel, int $days): int
    {
        $deleted = 0;
        Conversation::query()->where(fn (Builder $query): Builder => $query->where('panel', $panel->id)->orWhereLike('panel', addcslashes($panel->id, '%_\\').'/%'))
            ->where('last_message_at', '<', Date::now()->subDays($days))->select('id')
            ->chunkById(500, function (Collection $conversations) use (&$deleted): void {
                $ids = $conversations->modelKeys();
                ConversationMessage::query()->whereIn('conversation_id', $ids)->delete();
                $deleted += (int) Conversation::query()->whereKey($ids)->toBase()->delete();
            });

        return $deleted;
    }

    /** Lets the conversation of an answer take its next message, unless the answer waits for the user. */
    public function release(ConversationMessage $answer): void
    {
        Conversation::query()->whereKey($answer->conversation_id)->where('running_message_id', $answer->id)
            ->update(['last_message_at' => Date::now(), ...($answer->status === AnswerStatus::AwaitingApproval ? [] : ['running_message_id' => null])]);
    }

    public static function statusOf(ConversationMessage $answer): AnswerStatus
    {
        return $answer->status === AnswerStatus::Running && $answer->updated_at->lt(Date::now()->subSeconds(self::SILENCE)) ? AnswerStatus::Interrupted : $answer->status;
    }

    public static function metadata(ConversationMessage $answer, AnswerStatus $status): ConversationMessageMetadata
    {
        return new ConversationMessageMetadata($answer->conversation_id, self::time($answer->created_at), status: $status->toSchema());
    }

    /**
     * Takes the conversation for a new answer. An answer that waits is declined by the message, and one that died gets its
     * end.
     */
    private function claim(Conversation $conversation, string $next): void
    {
        $open = $this->open($conversation);
        $isFree = $open === null || match (self::statusOf($open)) {
            AnswerStatus::Running => false,
            AnswerStatus::AwaitingApproval => $this->decline($open),
            AnswerStatus::Interrupted => $open->writeWhile(AnswerStatus::Running, ['status' => AnswerStatus::Interrupted]),
            default => true,
        };
        $isTaken = $isFree && Conversation::query()->whereKey($conversation->id)->where('running_message_id', $conversation->running_message_id)
            ->update(['running_message_id' => $next, 'last_message_at' => Date::now()]) === 1;
        $isTaken || throw new ConflictHttpException;
        $this->emptyEarlier($conversation);
    }

    /** What the answers before the last one read: a later step reads it again if it needs it. */
    private function emptyEarlier(Conversation $conversation): void
    {
        $answers = $conversation->messages()->reorder()->where('role', ConversationMessage::ASSISTANT)->orderByDesc('position')->offset(1)->limit(self::WINDOW)->get();
        foreach ($answers as $answer) {
            $steps = Steps::read($answer->steps);
            if ($steps->isEmptied) {
                break;
            }
            $steps->empty();
            $answer->update(['steps' => $steps->toArray()]);
        }
    }

    private function decline(ConversationMessage $answer): bool
    {
        $steps = Steps::read($answer->steps);
        $transcript = new Transcript($answer->shownParts());
        foreach ($steps->waiting() as $frozen) {
            $steps->answer($frozen->answered(false));
            $steps->results[] = new CallResult($frozen->toolCallId, $frozen->tool, '{"error":"declined","message":"The user sent a message instead of approving this call, so nothing ran."}');
            $transcript->answer($frozen->id, false);
            $transcript->deny($frozen->toolCallId);
        }
        $steps->closeCalls();
        $steps->settle();

        return $answer->writeAsRead(AnswerStatus::AwaitingApproval, ['status' => AnswerStatus::Completed, 'parts' => StoredParts::write($transcript->parts), 'steps' => $steps->toArray()]);
    }

    /**
     * Keeps what an undo did with the run of a call, in the user's own conversation. Null once that is gone.
     */
    public function undid(UndoOrigin $call, UndoneRun $undone): ?UndoneCall
    {
        $question = $this->panel->assistant === null ? null : $this->own()->find($call->conversation)?->messages()->find($call->question);
        if ($question === null) {
            return null;
        }
        $steps = Steps::read($question->steps);
        $steps->undone[$call->call] = $undone;
        $question->update(['steps' => $steps->toArray()]);

        return new UndoneCall($call->conversation, $call->call, $undone);
    }

    /** @return Builder<Conversation> */
    private function own(): Builder
    {
        return Conversation::query()->where('user_id', Auth::id())->where('panel', $this->place());
    }

    private function place(): string
    {
        return $this->tenant->placeIn($this->panel->id);
    }

    private static function titled(string $text): string
    {
        $line = Str::squish($text);
        if (mb_strlen($line) <= self::TITLE) {
            return $line;
        }
        $cut = mb_substr($line, 0, self::TITLE + 1);
        $space = mb_strrpos($cut, ' ');

        return mb_substr($cut, 0, $space === false ? self::TITLE : $space);
    }

    private static function toSchema(Conversation $conversation, ?ConversationMessage $open): ConversationSchema
    {
        $status = $open === null ? null : self::statusOf($open);

        return new ConversationSchema($conversation->id, self::time($conversation->last_message_at), $conversation->title, $status?->isOpen() === true ? $status->toSchema() : Absent::Property);
    }

    /** @param list<SharedContextLabel> $labels */
    private static function ofUser(ConversationMessage $message, array $labels): ConversationMessageMetadata
    {
        return new ConversationMessageMetadata($message->conversation_id, self::time($message->created_at), $labels ?: Absent::Property);
    }

    private static function time(Carbon $time): string
    {
        return $time->toImmutable()->utc()->toIso8601ZuluString();
    }
}
