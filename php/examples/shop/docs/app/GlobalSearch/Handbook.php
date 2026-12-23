<?php

declare(strict_types=1);

namespace Docs\GlobalSearch;

// #region resources/global-search/9
use Halogen\GlobalSearch\GlobalSearchProvider;
use Halogen\Schema\GlobalSearchResult;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Str;

final class Handbook implements GlobalSearchProvider
{
    private const array PAGES = [
        'Packing fragile orders' => 'https://handbook.example.com/packing',
        'Refunds and returns' => 'https://handbook.example.com/refunds',
        'Shipping rates' => 'https://handbook.example.com/shipping',
    ];

    public function id(): string
    {
        return 'handbook';
    }

    public function label(): string
    {
        return 'Handbook';
    }

    public function results(string $search, Authenticatable $user): array
    {
        $found = [];
        foreach (self::PAGES as $title => $url) {
            if (Str::contains($title, $search, ignoreCase: true)) {
                $found[] = new GlobalSearchResult($title, $url);
            }
        }

        return $found;
    }
}
// #endregion resources/global-search/9
