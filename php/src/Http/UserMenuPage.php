<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelPage;

/**
 * The user menu as the page that its actions run on.
 *
 * @internal
 */
final class UserMenuPage extends PanelPage
{
    /** @param list<\Halogen\Action\Item|class-string<\Halogen\Action\PageAction<*>>> $actions */
    public function __construct(private readonly string $ability, private readonly array $actions) {}

    public function ability(): string
    {
        return $this->ability;
    }

    public function slug(): string
    {
        return 'user-menu';
    }

    public function headerActions(): array
    {
        return $this->actions;
    }
}
