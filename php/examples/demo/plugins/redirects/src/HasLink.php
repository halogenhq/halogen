<?php

declare(strict_types=1);

namespace Halogen\Redirects;

/** What the plugin asks of the model of the website's posts. */
interface HasLink
{
    /** What follows the post path in the link of this post under the slug. */
    public function linkEnding(string $slug): string;

    /** @return list<string> The endings of the links of every post. */
    public static function linkEndings(): array;
}
