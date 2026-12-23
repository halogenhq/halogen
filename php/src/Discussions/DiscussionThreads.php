<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\Http\SharedPanel;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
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

    public function __construct(private PanelDefinition $panel, private SharedPanel $shared, private Messages $messages, private DiscussionUsers $users, private MessageBody $body) {}

    public function page(DiscussionContext $context, Authenticatable $reader, ?string $before, ?string $seen): DiscussionThread
    {
        $page = $this->messages->page($this->users, $context, $before, self::PER_PAGE + 1);
        $shown = array_slice($page, 0, self::PER_PAGE);

        return new DiscussionThread(
            array_map(fn (StoredMessage $message): DiscussionMessage => $this->message($message, $context, $reader), array_reverse($shown)),
            $this->messages->unread($context, $reader, $seen),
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

        return new DiscussionPosted($this->message($message, $context, $writer), array_values($unnotified));
    }

    /** A discussion shows nobody's email address, which else names a user without a name. */
    public function user(Authenticatable $user): DiscussionUser
    {
        $shown = $this->shared->user($user);
        $isNamed = $this->panel->accounts->userName !== null || $shown->name !== $shown->email;

        return new DiscussionUser($shown->id, $isNamed ? $shown->name : (string) $shown->id, $shown->avatarUrl ?? Absent::Property);
    }

    private function message(StoredMessage $message, DiscussionContext $context, Authenticatable $reader): DiscussionMessage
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
            isOwn: $isOwn ?: Absent::Property,
            parentId: $message->parent ?? Absent::Property,
        );
    }
}
