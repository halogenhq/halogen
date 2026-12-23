<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\AssetModule;
use Halogen\Cluster;
use Halogen\HookComponent;
use Halogen\HookPage;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RenderHook;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Routing\Router;

/** Adds the redirects, the Check a link page and a link to Search Console, where the application places them. */
final class Redirects implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    /** @param class-string<Resource<*>> $posts The resource whose edit page says which old links lead to a post. */
    private function __construct(private readonly string $posts) {}

    /** @param class-string<Resource<*>> $posts */
    public static function make(string $posts): self
    {
        return new self($posts);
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
            ->navigationItems([$group === null ? $searchConsole : $searchConsole->group($group)])
            ->renderHooks([
                HookComponent::make(RenderHook::PageHeaderHeadingAfter, 'RedirectsNotice')
                    ->propsUsing(fn (Authenticatable $user, HookPage $page): array => self::notice($page->record))
                    ->resources([$this->posts])
                    ->pages([PageComponent::ResourcesEdit]),
                HookComponent::make(RenderHook::SidebarNavEnd, 'BrokenLinksNotice')
                    ->propsUsing(fn (Authenticatable $user, HookPage $page): array => self::brokenLinks("halogen.{$panel->id}.redirects.broken-links"))
                    ->visibleFor('create', Redirect::class),
            ])
            ->authenticatedRoutes(fn (Router $router) => $router->get('redirects/broken-links', BrokenLinks::class)->name('redirects.broken-links'))
            ->assetModules([
                AssetModule::embedded('redirects', __DIR__.'/../dist', 'redirects.js')
                    ->components(['RedirectsNotice', 'BrokenLinksNotice'])
                    ->stylesheets(['redirects.css'])
                    ->schema(1),
            ]);
    }

    /**
     * The elements put the links into the texts.
     *
     * @return array<string, mixed>
     */
    private static function notice(?Model $post): array
    {
        return [
            'postPath' => config()->string('redirects.post_path'),
            'oldLinks' => $post === null ? [] : Redirect::query()->where('post_id', $post->getKey())->orderBy('id')->pluck('from_path')->all(),
            'kept' => __('Renamed posts keep their old :path links.'),
            'oldLinksLead' => __("This post's old links lead here: :links."),
        ];
    }

    /** @return array<string, mixed> */
    private static function brokenLinks(string $route): array
    {
        $count = BrokenLinks::get()->count();

        return [
            'count' => $count,
            'url' => route($route, array_filter(['tenant' => app(CurrentTenant::class)->get()?->getRouteKey()])),
            'lead' => trans_choice(':count redirect leads nowhere.|:count redirects lead nowhere.', $count),
            'download' => __('Download the list'),
        ];
    }
}
