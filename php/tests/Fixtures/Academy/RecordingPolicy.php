<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Tests\Fixtures\Newsroom\Editor;

final class RecordingPolicy
{
    public function viewAny(Editor $user): bool
    {
        return true;
    }

    public function create(Editor $user): bool
    {
        return true;
    }

    public function update(Editor $user, Recording $recording): bool
    {
        return true;
    }

    public function delete(Editor $user, Recording $recording): bool
    {
        return true;
    }
}
