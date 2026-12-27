<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\Schema\DiscussionAnswerRead;
use Halogen\Schema\DiscussionAnswerStatus;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/** @internal */
final readonly class StoredMessage
{
    /**
     * @param  (Model&Authenticatable)|null  $author  Who asked, for an answer. Null once the account is gone.
     * @param  list<int|string>  $mentions
     * @param  DiscussionAnswerStatus|null  $answer  Of an answer of the assistant's alone.
     * @param  string|null  $answers  The message that it answers.
     */
    public function __construct(
        public string $id,
        public ?string $parent,
        public ?Model $author,
        public string $body,
        public array $mentions,
        public Carbon $createdAt,
        public ?Carbon $editedAt,
        public bool $isDeleted,
        public ?DiscussionAnswerStatus $answer = null,
        public ?string $answers = null,
        public ?DiscussionAnswerRead $read = null,
    ) {}

    public function isUnfinished(): bool
    {
        return $this->answer === DiscussionAnswerStatus::Running || $this->answer === DiscussionAnswerStatus::Failed;
    }

    /** Nobody but the user who asked sees an answer that failed. */
    public function isSeenBy(Authenticatable $reader): bool
    {
        return $this->answer !== DiscussionAnswerStatus::Failed || $this->isBy($reader);
    }

    public function isBy(Authenticatable $user): bool
    {
        return $this->author !== null && DiscussionUsers::keyOf($this->author) === DiscussionUsers::keyOf($user);
    }
}
