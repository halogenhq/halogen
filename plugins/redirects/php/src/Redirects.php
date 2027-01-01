<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Cluster;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Plugin;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * The website's redirects: the old addresses that renamed records keep, those that somebody adds, and with `missingPages()`
 * the addresses that the website has no page at. `AnswerOldLinks` answers a visitor with them.
 */
final class Redirects implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    /** @var list<class-string<Model&HasLink>> */
    private array $owners = [];

    /** @var list<string> */
    private array $externalOrigins = [];

    private bool $hasMissingPages = false;

    /** @var list<string> What a scanner asks for, files whose name starts with a dot, and an API's routes. */
    private array $ignoredPaths = ['/wp-*', '*.php', '*/.*', '/api/*'];

    private bool $isAcrossTenants = false;

    public static function make(): self
    {
        return new self;
    }

    /**
     * Keeps the old address of a renamed record of the model, and forgets it with the record. It hears each save that fires
     * the model's events, in the panel or anywhere else. An update of a whole query fires none.
     *
     * @param  class-string<Model&HasLink>  $model
     */
    public function owner(string $model): self
    {
        $this->owners[] = $model;

        return $this;
    }

    /**
     * Lets a redirect lead to another website, each named by its scheme and host, such as `https://shop.example`. None unless
     * set, so that nobody sends the website's visitors to a stranger's.
     *
     * @param  list<string>  $origins
     */
    public function externalOrigins(array $origins): self
    {
        $this->externalOrigins = $origins;

        return $this;
    }

    /**
     * Lists the addresses that visitors asked for and that the website has no page at. Each visit writes to the database, within
     * limits: at most 10 new addresses and 300 visits a minute, and 10,000 addresses in all.
     */
    public function missingPages(): self
    {
        $this->hasMissingPages = true;

        return $this;
    }

    /**
     * Leaves the addresses that match out of the missing pages, in which `*` stands for any characters. They replace the
     * plugin's own, which the README lists.
     *
     * @param  list<string>  $paths
     */
    public function ignoredPaths(array $paths): self
    {
        $this->ignoredPaths = $paths;

        return $this;
    }

    /** Takes one list for every tenant, on a panel that has tenants: whoever sees the pages sees them all. */
    public function acrossTenants(): self
    {
        $this->isAcrossTenants = true;

        return $this;
    }

    /** @param class-string<Cluster> $cluster Holds the pages. */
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
        $panel->resources([RedirectResource::class])->onBoot($this->boot(...));
        if ($this->hasMissingPages) {
            $panel->resources([MissingPageResource::class])
                ->onPrune('missing pages', fn (): int => MissingPage::query()->whereNull('ignored_at')->where('last_seen_at', '<', now()->subDays(30))->toBase()->delete());
        }
    }

    private function boot(PanelInfo $panel): void
    {
        if ($panel->tenant !== null && ! $this->isAcrossTenants) {
            throw new LogicException("The [redirects] plugin of the [{$panel->id}] panel: the panel has tenants, and the redirects are one list for all of them. Call acrossTenants() where whoever sees the page may see every tenant's, or leave the plugin off this panel.");
        }
        foreach ($this->externalOrigins as $origin) {
            if (! Address::isOrigin($origin)) {
                throw new LogicException("The [redirects] plugin of the [{$panel->id}] panel: externalOrigins() names [{$origin}], which isn't a scheme and a host alone, such as `https://shop.example`.");
            }
        }
        $website = app(Website::class);
        if (! $website->open($this->externalOrigins, $this->ignoredPaths, $this->hasMissingPages, $this->owners)) {
            throw new LogicException("The [redirects] plugin of the [{$panel->id}] panel: another panel adds the plugin with other settings, and the website has one list of redirects. Give both the same owner(), externalOrigins(), missingPages() and ignoredPaths().");
        }
        $website->addPanel($panel);
    }
}
