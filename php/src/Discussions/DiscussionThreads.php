<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\Http\SharedPanel;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\DiscussionAnswer;
use Halogen\Schema\DiscussionAnswerStatus;
use Halogen\Schema\DiscussionAssistant;
use Halogen\Schema\DiscussionMessage;
use Halogen\Schema\DiscussionPosted;
use Halogen\Schema\DiscussionThread;
use Halogen\Schema\DiscussionUser;
use Illuminate\Contracts\Auth\Authenticatable;

/**
 * A discussion as one of its readers sees it.
 *
 * @internal
 */
final readonly class DiscussionThreads
{
    private const int PER_PAGE = 50;

    public function __construct(private PanelDefinition $panel, private SharedPanel $shared, private Messages $messages, private DiscussionUsers $users, private MessageBody $body, private Mutes $mutes) {}

    /** @param bool $mayAsk Whether the assistant takes the reader's questions. */
    public function page(DiscussionContext $context, Authenticatable $reader, ?string $before, ?string $seen, bool $mayAsk): DiscussionThread
    {
        $page = $this->messages->page($this->users, $context, $before, self::PER_PAGE + 1);
        $shown = array_slice($page, 0, self::PER_PAGE);
        $seenByReader = array_values(array_filter(array_reverse($shown), fn (StoredMessage $message): bool => $message->isSeenBy($reader)));

        return new DiscussionThread(
            $this->messages($seenByReader, $context, $reader),
            $this->messages->unread($context, $reader, $seen),
            assistant: $mayAsk && $context->reads !== null ? new DiscussionAssistant($context->reads, isAnswering: $this->messages->isAnswering($context) ?: Absent::Property) : Absent::Property,
            before: count($page) > count($shown) ? $shown[count($shown) - 1]->id : Absent::Property,
            canPost: $context->canPost ?: Absent::Property,
        );
    }

    /** @param list<int|string> $mentions As the browser sent them. */
    public function posted(DiscussionContext $context, Authenticatable $writer, string $id, array $mentions): DiscussionPosted
    {
        $message = $this->messages->find($this->users, $context, $id) ?? abort(404);
        $told = array_map(strval(...), $message->mentions);
        $unnotified = array_filter(Posts::distinct($mentions, $writer), fn (int|string $key): bool => ! in_array((string) $key, $told, true));

        return new DiscussionPosted($this->messages([$message], $context, $writer)[0], array_values($unnotified));
    }

    /** @return string The ID of the message, which starts a thread. */
    public function opening(DiscussionContext $context, string $id): string
    {
        $message = $this->messages->find($this->users, $context, $id);

        return $message !== null && $message->parent === null ? $message->id : abort(404);
    }

    /** A discussion shows nobody's email address, which else names a user without a name. */
    public function user(Authenticatable $user): DiscussionUser
    {
        $shown = $this->shared->user($user);
        $isNamed = $this->panel->accounts->userName !== null || $shown->name !== $shown->email;

        return new DiscussionUser($shown->id, $isNamed ? $shown->name : (string) $shown->id, $shown->avatarUrl ?? Absent::Property);
    }

    /**
     * @param  list<StoredMessage>  $messages
     * @return list<DiscussionMessage>
     */
    private function messages(array $messages, DiscussionContext $context, Authenticatable $reader): array
    {
        $keepsMutes = $this->panel->collaboration->keepsMutes;
        $threads = array_map(fn (StoredMessage $message): string => $message->id, array_filter($messages, fn (StoredMessage $message): bool => $message->parent === null));
        $muted = $keepsMutes ? $this->mutes->muted($reader, array_values($threads)) : [];

        return array_map(fn (StoredMessage $message): DiscussionMessage => $message->answer === null
            ? $this->message($message, $context, $reader, $keepsMutes && $message->parent === null ? in_array($message->id, $muted, true) : Absent::Property)
            : $this->answer($message, new DiscussionAnswer($message->answer, $message->read ?? Absent::Property), $context, $reader), $messages);
    }

    private function answer(StoredMessage $message, DiscussionAnswer $answer, DiscussionContext $context, Authenticatable $reader): DiscussionMessage
    {
        $isOwn = $message->isBy($reader);

        return new DiscussionMessage(
            bodyHtml: '',
            createdAt: (string) $message->createdAt->toJSON(),
            id: $message->id,
            answer: $answer,
            author: $message->author === null ? Absent::Property : $this->user($message->author),
            body: $answer->status === DiscussionAnswerStatus::Completed && ! $message->isDeleted ? $message->body : Absent::Property,
            canDelete: ! $message->isDeleted && ($isOwn || $context->canModerate) ?: Absent::Property,
            deleted: $message->isDeleted ?: Absent::Property,
            isOwn: $isOwn ?: Absent::Property,
            parentId: $message->parent ?? Absent::Property,
        );
    }

    private function message(StoredMessage $message, DiscussionContext $context, Authenticatable $reader, bool|Absent $isMuted): DiscussionMessage
    {
        $isOwn = $message->isBy($reader);
        $canEdit = ! $message->isDeleted && ($isOwn || $context->canModerate);

        return new DiscussionMessage(
            bodyHtml: $message->isDeleted ? '' : $this->body->html($message->body),
            createdAt: (string) $message->createdAt->toJSON(),
            id: $message->id,
            author: $message->author === null ? Absent::Property : $this->user($message->author),
            body: $canEdit ? $message->body : Absent::Property,
            canDelete: $canEdit ?: Absent::Property,
            canEdit: $canEdit ?: Absent::Property,
            deleted: $message->isDeleted ?: Absent::Property,
            editedAt: $message->editedAt?->toJSON() ?? Absent::Property,
            isMuted: $isMuted,
            isOwn: $isOwn ?: Absent::Property,
            parentId: $message->parent ?? Absent::Property,
        );
    }
}
