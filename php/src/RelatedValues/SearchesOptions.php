<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

/** A related value whose component finds options on the server as the user types. */
interface SearchesOptions
{
    /**
     * Leave out what the user can't choose, since none of these is `disabled()`.
     *
     * @return array<string|Option> The options that match, each an `Option`, or a label by its value.
     */
    public function search(string $search): array;

    /**
     * @param  list<string>  $values  Those that the form holds.
     * @return array<string|Option> Those options, as `search()` gives them.
     */
    public function labels(array $values): array;
}
