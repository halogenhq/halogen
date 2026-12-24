<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

/** A related value whose component finds options on the server as the user types. */
interface SearchesOptions
{
    /** @return array<string> The labels of the options that match, by their values. */
    public function search(string $search): array;

    /**
     * @param  list<string>  $values  Those that the form holds.
     * @return array<string> Their labels, by value.
     */
    public function labels(array $values): array;
}
