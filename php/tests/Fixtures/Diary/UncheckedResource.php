<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Diary;

final class UncheckedResource extends CountedResource
{
    public function hasVersionCheck(): bool
    {
        return false;
    }
}
