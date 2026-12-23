<?php

declare(strict_types=1);

namespace Halogen\GlobalSearch;

use Halogen\Schema\GlobalSearchResult;
use Illuminate\Contracts\Auth\Authenticatable;

/** A search of the application's own, such as a help center's articles, whose results follow those of the resources. */
interface GlobalSearchProvider
{
    /** One for each provider of the panel, in kebab case. */
    public function id(): string;

    /** The heading of its results, in the user's language. */
    public function label(): string;

    /**
     * What the user finds, in order. The provider decides what they may see.
     *
     * @param  string  $search  Never empty, and 1,000 characters at most.
     * @return list<GlobalSearchResult>
     */
    public function results(string $search, Authenticatable $user): array;
}
