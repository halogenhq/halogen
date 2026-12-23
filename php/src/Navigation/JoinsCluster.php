<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Halogen\Cluster;
use Halogen\PanelPage;
use Halogen\Resource;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;

/** A resource or a page, whose item the sidebar or a cluster's own navigation shows. */
trait JoinsCluster
{
    use ShowsInNavigation;

    /** The icon while the item's pages are open. */
    public function navigationActiveIcon(): Icon|CustomIcon|null
    {
        return null;
    }

    /**
     * The resource or the page of the same group whose item this one shows under.
     *
     * @return class-string<Resource<*>|PanelPage>|null
     */
    public function navigationParentItem(): ?string
    {
        return null;
    }

    /** False leaves the item out. Its pages stay open to those whom the policy allows. */
    public function hasNavigation(): bool
    {
        return true;
    }

    /**
     * The cluster that gathers it with others: its pages go under the cluster's path, and its item leaves the sidebar.
     *
     * @return class-string<Cluster>|null
     */
    public function cluster(): ?string
    {
        return null;
    }

    /** @internal */
    public function path(): string
    {
        return $this->clusteredPath();
    }

    private function clusteredPath(): string
    {
        $cluster = $this->cluster();

        return $cluster === null ? $this->slug() : Cluster::of($cluster)->slug()."/{$this->slug()}";
    }
}
