<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

/** Everyone keeps a series, of issues, tags and leads that their own policy may hide. */
final class SeriesPolicy
{
    public function viewAny(): bool
    {
        return true;
    }

    public function create(): bool
    {
        return true;
    }

    public function update(): bool
    {
        return true;
    }

    public function delete(): bool
    {
        return true;
    }

    public function choose(Editor $user): bool
    {
        return $user->role !== 'intern';
    }
}
