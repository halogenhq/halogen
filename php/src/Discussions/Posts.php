<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Closure;
use Halogen\Events\DiscussionChanged;
use Halogen\Http\Catalog;
use Halogen\I18n\Timezone;
use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Halogen\Schema\DiscussionAnswerStatus;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;

/**
 * Writes the messages of a discussion, and tells those whom each is for.
 *
 * @internal
 */
final readonly class Posts
{
    private const int MENTIONS = 20;

    public function __construct(
        private PanelDefinition $panel,
        private CurrentTenant $tenant,
        private Messages $messages,
        private DiscussionUsers $users,
        private DiscussionAccess $access,
        private DiscussionThreads $threads,
        private Mutes $mutes,
    ) {}

    /**
     * @param  class-string<PanelPage|\Halogen\Resource<Model>>  $resource  The resource's or the page's.
     * @param  Closure(): DiscussionContext  $context  Finds it again in the write's transaction, on the locked record.
     * @param  list<int|string>  $mentions
     * @param  bool  $asks  Whether the assistant answers it, which the caller let the author ask.
     * @return string The message's ID.
     */
    public function post(string $resource, Closure $context, Authenticatable $author, ?string $replied, string $body, array $mentions, bool $asks): string
    {
        $mentioned = $this->mentioned($context(), $author, $mentions);
        [$id, $thread, $held, $answer] = $this->messages->connection()->transaction(function () use ($context, $author, $replied, $body, $mentioned, $asks): array {
            $held = $context();
            abort_unless($held->canPost, 403);
            $thread = $replied === null ? null : $this->threadOf($held, $replied);

            $id = $this->messages->add($held, $author, $thread, $body, self::keysOf($mentioned));

            return [$id, $thread, $held, $asks ? $this->startAnswer($held, $author, $id, $thread ?? $id) : null];
        });
        $this->tell($resource, $held, $author, $mentioned, DiscussionReason::Mention, $body);
        if ($thread !== null) {
            $told = array_map(DiscussionUsers::keyOf(...), [$author, ...$mentioned]);
            $writers = array_filter($this->users->find($this->messages->writersOf($held, $thread)), fn (Authenticatable $user): bool => ! in_array(DiscussionUsers::keyOf($user), $told, true) && ! $this->mutes->isMuted($user, $thread));
            $this->tell($resource, $held, $author, $this->access->readersOf($held, array_values($writers)), DiscussionReason::Reply, $body);
        }
        $this->announce($held, $id);
        if ($answer !== null) {
            $this->ask($resource, $held, $author, $answer);
        }

        return $id;
    }

    /**
     * Asks again what the assistant failed to answer.
     *
     * @param  class-string<PanelPage|\Halogen\Resource<Model>>  $resource
     * @param  Closure(): DiscussionContext  $context
     * @param  string  $id  The answer that failed.
     * @return string The ID of the one that runs.
     */
    public function askAgain(string $resource, Closure $context, Authenticatable $asker, string $id): string
    {
        [$answer, $held] = $this->messages->connection()->transaction(function () use ($context, $asker, $id): array {
            $held = $context();
            abort_unless($held->canPost, 403);
            $failed = $this->failed($held, $asker, $id, isLocked: true);
            $question = $this->messages->find($this->users, $held, (string) $failed->answers, isLocked: true);
            abort_if($question === null || $question->isDeleted, 422, Catalog::current()->message('discussions.reply_gone'));
            $this->messages->forget($id);

            return [$this->startAnswer($held, $asker, $question->id, $question->parent ?? $question->id), $held];
        });
        $this->announce($held, $answer);
        $this->ask($resource, $held, $asker, $answer);

        return $answer;
    }

    /** The answer that failed, which its asker alone has. */
    public function failed(DiscussionContext $context, Authenticatable $asker, string $id, bool $isLocked = false): StoredMessage
    {
        $answer = $this->messages->find($this->users, $context, $id, $isLocked);

        return $answer?->answer === DiscussionAnswerStatus::Failed && $answer->isBy($asker) ? $answer : abort(404);
    }

    /**
     * Only a mention that the edit adds tells its user.
     *
     * @param  class-string<PanelPage|\Halogen\Resource<Model>>  $resource
     * @param  Closure(): DiscussionContext  $context
     * @param  list<int|string>  $mentions
     */
    public function edit(string $resource, Closure $context, Authenticatable $editor, string $id, string $body, array $mentions): void
    {
        $mentioned = $this->mentioned($context(), $editor, $mentions);
        [$before, $held] = $this->messages->connection()->transaction(function () use ($context, $editor, $id, $body, $mentioned): array {
            $held = $context();
            $message = $this->editable($held, $editor, $id, isLocked: true);
            $this->messages->edit($id, $body, self::keysOf($mentioned));

            return [array_map(strval(...), $message->mentions), $held];
        });
        $added = array_values(array_filter($mentioned, fn (Authenticatable $user): bool => ! in_array(DiscussionUsers::keyOf($user), $before, true)));
        $this->tell($resource, $held, $editor, $added, DiscussionReason::Mention, $body);
        $this->announce($held, $id);
    }

    /** @param Closure(): DiscussionContext $context */
    public function delete(Closure $context, Authenticatable $user, string $id): void
    {
        $held = $this->messages->connection()->transaction(function () use ($context, $user, $id): DiscussionContext {
            $held = $context();
            $message = $this->writable($held, $user, $id, isLocked: true);
            $message->isUnfinished() ? $this->messages->forget($id) : $this->messages->delete($id);

            return $held;
        });
        $this->announce($held, $id);
    }

    /** The message, which its author and the moderators may edit, unless the assistant wrote it. */
    public function editable(DiscussionContext $context, Authenticatable $user, string $id, bool $isLocked = false): StoredMessage
    {
        $message = $this->writable($context, $user, $id, $isLocked);
        abort_if($message->answer !== null, 403);

        return $message;
    }

    /** The message, which its author and the moderators may delete. That of an answer is who asked. */
    private function writable(DiscussionContext $context, Authenticatable $user, string $id, bool $isLocked = false): StoredMessage
    {
        $message = $this->messages->find($this->users, $context, $id, $isLocked);
        abort_if($message === null || $message->isDeleted || ! $message->isSeenBy($user), 404);
        abort_unless($message->isBy($user) || $context->canModerate, 403);

        return $message;
    }

    /**
     * The users whom a message mentions, once each and without the one who writes it.
     *
     * @param  list<int|string>  $mentions
     * @return array<string, int|string> As the browser sent each, by its text.
     */
    public static function distinct(array $mentions, Authenticatable $author): array
    {
        $distinct = Arr::except(array_combine(array_map(strval(...), array_reverse($mentions)), array_reverse($mentions)), DiscussionUsers::keyOf($author));

        /** @var array<string, int|string> */
        return array_slice(array_reverse($distinct, preserve_keys: true), 0, self::MENTIONS, preserve_keys: true);
    }

    /**
     * @param  list<int|string>  $mentions
     * @return list<Model&Authenticatable> Those who read the discussion.
     */
    private function mentioned(DiscussionContext $context, Authenticatable $author, array $mentions): array
    {
        return $this->access->readersOf($context, $this->users->find(self::distinct($mentions, $author)));
    }

    /** A reply to a reply joins its thread, which stays one level deep. */
    private function threadOf(DiscussionContext $context, string $replied): string
    {
        $message = $this->messages->find($this->users, $context, $replied, isLocked: true);
        abort_if($message === null || $message->isDeleted, 422, Catalog::current()->message('discussions.reply_gone'));

        return $message->parent ?? $message->id;
    }

    /**
     * @param  class-string<PanelPage|\Halogen\Resource<Model>>  $resource
     * @param  list<Model&Authenticatable>  $users
     */
    private function tell(string $resource, DiscussionContext $context, Authenticatable $author, array $users, DiscussionReason $reason, string $body): void
    {
        $tenant = $this->tenant->get();
        foreach ($users as $user) {
            DeliverMessage::dispatch(new Delivery(
                $this->panel->id,
                $resource,
                $context->type,
                $context->key,
                $tenant === null ? null : $this->panel->tenancy->keyOf($tenant),
                $reason,
                $this->threads->user($author)->name,
                MessageBody::excerpt($body),
                DiscussionUsers::keyOf($user),
                app()->getLocale(),
                Timezone::current(),
            ));
        }
    }

    /** One answer runs at a time, so a second question waits for it. */
    public function refuseWhileAnswering(DiscussionContext $context): void
    {
        abort_if($this->messages->isAnswering($context), 409, Catalog::current()->message('discussions.assistant.busy'));
    }

    private function startAnswer(DiscussionContext $context, Authenticatable $asker, string $question, string $thread): string
    {
        $this->refuseWhileAnswering($context);

        return $this->messages->addAnswer($context, $asker, $question, $thread);
    }

    /** @param class-string<PanelPage|\Halogen\Resource<Model>> $resource */
    private function ask(string $resource, DiscussionContext $context, Authenticatable $asker, string $answer): void
    {
        $tenant = $this->tenant->get();
        AnswerQuestion::dispatch(new AssistantQuestion(
            $this->panel->id,
            $resource,
            $context->type,
            $context->key,
            $tenant === null ? null : $this->panel->tenancy->keyOf($tenant),
            $context->channel,
            $answer,
            DiscussionUsers::keyOf($asker),
            app()->getLocale(),
            Timezone::current(),
        ));
    }

    private function announce(DiscussionContext $context, string $id): void
    {
        if ($context->channel !== null) {
            broadcast(new DiscussionChanged($context->channel, $id))->toOthers();
        }
    }

    /**
     * @param  list<Model&Authenticatable>  $users
     * @return list<int|string>
     */
    private static function keysOf(array $users): array
    {
        return array_map(function (Model $user): int|string {
            $key = $user->getKey();

            return is_int($key) || is_string($key) ? $key : '';
        }, $users);
    }
}
