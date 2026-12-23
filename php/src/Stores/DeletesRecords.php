<?php

declare(strict_types=1);

namespace Halogen\Stores;

/** What a store needs for the delete actions. */
interface DeletesRecords
{
    public function delete(string $key): void;
}
