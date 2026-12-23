<?php

declare(strict_types=1);

namespace Halogen\Discussions;

/** @internal */
final readonly class DiscussionSettings
{
    /** @param non-empty-list<string> $search The columns of the user that a mention is searched in. */
    public function __construct(public array $search) {}
}
