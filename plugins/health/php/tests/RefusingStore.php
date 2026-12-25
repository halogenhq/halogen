<?php

declare(strict_types=1);

namespace Halogen\Health\Tests;

use Illuminate\Support\Collection;
use RuntimeException;
use Spatie\Health\ResultStores\ResultStore;
use Spatie\Health\ResultStores\StoredCheckResults\StoredCheckResults;

final class RefusingStore implements ResultStore
{
    public function save(Collection $checkResults): void
    {
        throw new RuntimeException('The disk is full.');
    }

    public function latestResults(): ?StoredCheckResults
    {
        return null;
    }
}
