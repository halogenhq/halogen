<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lexicon;

final class TermPolicy
{
    public function viewAny(): bool
    {
        return true;
    }

    public function view(): bool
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

    public function proofread(): bool
    {
        return false;
    }
}
