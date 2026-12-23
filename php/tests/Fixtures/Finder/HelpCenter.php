<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Finder;

use Halogen\GlobalSearch\GlobalSearchProvider;
use Halogen\Schema\GlobalSearchResult;
use Illuminate\Contracts\Auth\Authenticatable;

final class HelpCenter implements GlobalSearchProvider
{
    /** @var list<string> */
    public static array $searches = [];

    public function id(): string
    {
        return 'help-center';
    }

    public function label(): string
    {
        return 'Help center';
    }

    public function results(string $search, Authenticatable $user): array
    {
        self::$searches[] = $search;

        return $search === 'help' ? [new GlobalSearchResult('Writing a post', '/help/posts'), new GlobalSearchResult('Trap', 'data:text/html,x')] : [];
    }
}
