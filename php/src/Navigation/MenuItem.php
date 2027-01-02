<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Closure;
use Halogen\Action\Item;
use Halogen\Action\PageAction;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Widgets\ListUrl;
use Illuminate\Contracts\Auth\Authenticatable;

/** A link or an action of the user menu. */
final class MenuItem
{
    use TakesAbility;

    public private(set) string|Closure|null $url = null;

    public private(set) Icon|CustomIcon|null $icon = null;

    public private(set) Color|CustomColor|null $color = null;

    public private(set) bool $opensInNewTab = false;

    /** @param Item|class-string<PageAction<*>>|null $action */
    private function __construct(public readonly ?string $label, public readonly Item|string|null $action = null) {}

    public static function make(string $label): self
    {
        return new self($label);
    }

    /**
     * Runs an action, whose definition labels the item. Its ability decides who sees it.
     *
     * @param  Item|class-string<PageAction<*>>  $action
     */
    public static function action(Item|string $action): self
    {
        return new self(null, $action);
    }

    public function url(string $url): self
    {
        $this->url = $url;

        return $this;
    }

    /**
     * Works out the URL for the user. Null hides the item.
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser): (string|ListUrl<*>|null)  $url
     */
    public function urlUsing(Closure $url): self
    {
        $this->url = $url;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    public function openUrlInNewTab(): self
    {
        $this->opensInNewTab = true;

        return $this;
    }

    /**
     * What keeps it from the menu, for the boot check.
     *
     * @internal
     */
    public function problem(): ?string
    {
        return match (true) {
            $this->action !== null && $this->url !== null => 'an item of the user menu runs an action and leads to a URL: keep one of them.',
            $this->action === null && $this->url === null => "the user menu's item [{$this->label}] leads nowhere: call url() or urlUsing().",
            default => null,
        };
    }
}
