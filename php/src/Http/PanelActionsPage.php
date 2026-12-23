<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\Item;
use Halogen\Action\PageAction;
use Halogen\PanelPage;

/**
 * A part of the panel that isn't a page, such as the user menu, as the page that its actions run on.
 *
 * @internal
 */
final class PanelActionsPage extends PanelPage
{
    /** @param list<Item|class-string<PageAction<*>>> $actions */
    public function __construct(private readonly string $slug, private readonly string $ability, private readonly array $actions) {}

    public function ability(): string
    {
        return $this->ability;
    }

    public function slug(): string
    {
        return $this->slug;
    }

    public function headerActions(): array
    {
        return $this->actions;
    }
}
