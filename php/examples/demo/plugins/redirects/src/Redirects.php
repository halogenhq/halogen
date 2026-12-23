<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Cluster;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\Icon;

/** Adds the redirects, the Check a link page and a link to Search Console, where the application places them. */
final class Redirects implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    public static function make(): self
    {
        return new self;
    }

    /** @param class-string<Cluster> $cluster Holds both pages. The link to Search Console joins the cluster's group. */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    public function id(): string
    {
        return 'redirects';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $searchConsole = NavigationItem::make('Search Console')
            ->url('https://search.google.com/search-console/index?resource_id='.config()->string('redirects.search_console_property'))
            ->openUrlInNewTab()
            ->icon(Icon::SearchCheck)
            ->visibleFor('create', Redirect::class);
        $group = $this->cluster === null ? $this->navigationGroup : Cluster::of($this->cluster)->navigationGroup();

        $panel
            ->resources([RedirectResource::class])
            ->pages([CheckLinkPage::class])
            ->navigationItems([$group === null ? $searchConsole : $searchConsole->group($group)]);
    }
}
