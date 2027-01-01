<?php

declare(strict_types=1);

namespace Halogen\HeadlineNotice;

use Halogen\AssetModule;
use Halogen\HookComponent;
use Halogen\HookPage;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Redirects\Redirect;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RenderHook;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;

/**
 * Tells the writer who edits a post which old links still lead to it, beside the Redirects plugin, which keeps them. The
 * editors get a link to the website's Search Console property.
 */
final class HeadlineNotice implements Plugin
{
    private ?string $navigationGroup = null;

    /** @param class-string<Resource<*>> $posts */
    private function __construct(private readonly string $posts) {}

    /** @param class-string<Resource<*>> $posts The resource whose edit page shows the banner. */
    public static function make(string $posts): self
    {
        return new self($posts);
    }

    /** The sidebar's group of the link to Search Console. */
    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    public function id(): string
    {
        return 'headline-notice';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $searchConsole = NavigationItem::make('Search Console')
            ->url('https://search.google.com/search-console/index?resource_id='.config()->string('headline-notice.search_console_property'))
            ->openUrlInNewTab()
            ->icon(Icon::SearchCheck)
            ->visibleFor('create', Redirect::class);

        $panel
            ->navigationItems([$this->navigationGroup === null ? $searchConsole : $searchConsole->group($this->navigationGroup)])
            ->renderHooks([
                HookComponent::make(RenderHook::PageHeaderHeadingAfter, 'HeadlineNotice')
                    ->propsUsing(fn (Authenticatable $user, HookPage $page): array => self::props($page->record))
                    ->resources([$this->posts])
                    ->pages([PageComponent::ResourcesEdit]),
            ])
            ->assetModules([
                AssetModule::embedded('headline-notice', __DIR__.'/../dist', 'headline-notice.js')
                    ->components(['HeadlineNotice'])
                    ->stylesheets(['headline-notice.css'])
                    ->schema(1),
            ]);
    }

    /**
     * The element puts the links into the texts.
     *
     * @return array<string, mixed>
     */
    private static function props(?Model $post): array
    {
        return [
            'postPath' => config()->string('headline-notice.post_path'),
            'oldLinks' => $post === null ? [] : Redirect::of($post)->pluck('from_path')->all(),
            'kept' => __('Renamed posts keep their old :path links.'),
            'oldLinksLead' => __("This post's old links lead here: :links."),
        ];
    }
}
