<?php

declare(strict_types=1);

namespace Tests;

use Halogen\Testing\HttpCases;

final class ForgeCases
{
    private static ?HttpCases $cases = null;

    public static function read(): HttpCases
    {
        // Shop runs the cases of `home`, `releases`, `smoke` and `samples`.
        return self::$cases ??= HttpCases::read(__DIR__.'/../../../../conformance/http')
            ->knownMissing(__DIR__.'/known-missing.json')
            ->except('home', 'releases', 'smoke', 'samples');
    }
}
