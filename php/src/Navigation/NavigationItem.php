<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Closure;
use Halogen\Cluster;
use Halogen\PanelPage;
use Halogen\Resource;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Widgets\ListUrl;
use Illuminate\Contracts\Auth\Authenticatable;
use UnitEnum;

/** An item that the panel adds to the sidebar, or the item of a resource, a page or a cluster with settings of its own. */
final class NavigationItem
{
    use TakesAbility;

    public private(set) string|Closure|null $url = null;

    public private(set) Icon|CustomIcon|null $icon = null;

    public private(set) Icon|CustomIcon|null $activeIcon = null;

    public private(set) UnitEnum|string|null $group = null;

    public private(set) ?int $sort = null;

    /** @var class-string<Resource<*>|PanelPage>|null */
    public private(set) ?string $parent = null;

    public private(set) bool $opensInNewTab = false;

    public private(set) ?Closure $badge = null;

    /** @param class-string<Resource<*>|PanelPage|Cluster>|null $target */
    private function __construct(public readonly ?string $label, public readonly ?string $target = null) {}

    public static function make(string $label): self
    {
        return new self($label);
    }

    /**
     * Takes the place of the item that the panel would add for it. What it doesn't set stays, and only those who may open
     * the page see it.
     *
     * @param  class-string<Resource<*>|PanelPage|Cluster>  $target
     */
    public static function for(string $target): self
    {
        return new self(null, $target);
    }

    public function url(string $url): self
    {
        $this->url = $url;

        return $this;
    }

    /**
     * Works out the URL for the user, as in `fn (): string => PostResource::createUrl()`. Null hides the item.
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

    /** The icon while the item's page is open. */
    public function activeIcon(Icon|CustomIcon $icon): self
    {
        $this->activeIcon = $icon;

        return $this;
    }

    public function group(UnitEnum|string $group): self
    {
        $this->group = $group;

        return $this;
    }

    /** The items with a sort come first in their group, lowest first. */
    public function sort(int $sort): self
    {
        $this->sort = $sort;

        return $this;
    }

    /**
     * Shows the item under another of its group.
     *
     * @param  class-string<Resource<*>|PanelPage>  $parent
     */
    public function parentItem(string $parent): self
    {
        $this->parent = $parent;

        return $this;
    }

    public function openUrlInNewTab(): self
    {
        $this->opensInNewTab = true;

        return $this;
    }

    /**
     * The badge beside the label, read after the page shows. Null shows none.
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser): (NavigationBadge|null)  $badge
     */
    public function badgeUsing(Closure $badge): self
    {
        $this->badge = $badge;

        return $this;
    }

    /**
     * What keeps it from the sidebar, for the boot check.
     *
     * @internal
     */
    public function problem(): ?string
    {
        return match (true) {
            $this->target !== null && $this->url !== null => "the item of {$this->target} leads to its page: remove its URL.",
            $this->target === null && $this->url === null => "the item [{$this->label}] leads nowhere: call url() or urlUsing().",
            default => null,
        };
    }
}
