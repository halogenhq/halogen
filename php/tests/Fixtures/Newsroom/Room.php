<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

/** A publication with a record of each model. */
final readonly class Room
{
    public function __construct(
        public Publication $publication,
        public Issue $issue,
        public Tag $tag,
        public Venue $venue,
        public Article $article,
        public Series $series,
    ) {}
}
