<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/** @internal */
final readonly class StoredMessage
{
    /**
     * @param  (Model&Authenticatable)|null  $author  Null once the account is gone.
     * @param  list<int|string>  $mentions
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
    ) {}

    public function isBy(Authenticatable $user): bool
    {
        return $this->author !== null && DiscussionUsers::keyOf($this->author) === DiscussionUsers::keyOf($user);
    }
}
