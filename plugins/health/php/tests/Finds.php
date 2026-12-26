<?php

declare(strict_types=1);

namespace Halogen\Health\Tests;

use Closure;
use Spatie\Health\Checks\Check;
use Spatie\Health\Checks\Result;

/** Finds what the test says. */
final class Finds extends Check
{
    /** @var Closure(): Result */
    private Closure $result;

    /** @param Closure(): Result $result */
    public static function that(string $name, Closure $result): self
    {
        $check = self::new()->name($name);
        $check->result = $result;

        return $check;
    }

    public function run(): Result
    {
        return ($this->result)();
    }
}
