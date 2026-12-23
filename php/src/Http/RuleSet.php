<?php

declare(strict_types=1);

namespace Halogen\Http;

/**
 * What Laravel's validator takes of a form, by the path of each value.
 *
 * @internal
 */
final class RuleSet
{
    /** @var array<string, list<mixed>> */
    public array $rules = [];

    /** @var array<string, string> */
    public array $messages = [];

    /** @var array<string, string> */
    public array $labels = [];
}
