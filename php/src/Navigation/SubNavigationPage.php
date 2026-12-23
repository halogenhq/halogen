<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Halogen\Action\Page;

/** A page of a record, which its other pages show as a tab. */
final readonly class SubNavigationPage
{
    private function __construct(public Page $page) {}

    public static function view(): self
    {
        return new self(Page::View);
    }

    public static function edit(): self
    {
        return new self(Page::Edit);
    }
}
