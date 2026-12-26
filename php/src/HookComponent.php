<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Navigation\TakesAbility;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RenderHook;
use Illuminate\Contracts\Auth\Authenticatable;

/** A component of an asset module that the panel's layout renders in one of its places, such as the end of the sidebar. */
final class HookComponent
{
    use TakesAbility;

    /**
     * @internal
     *
     * @var array<string, mixed>
     */
    public private(set) array $props = [];

    /** @internal */
    public private(set) ?Closure $propsUsing = null;

    /**
     * @internal
     *
     * @var list<class-string<Resource<*>>>
     */
    public private(set) array $resources = [];

    /**
     * @internal
     *
     * @var list<PageComponent>
     */
    public private(set) array $pages = [];

    private function __construct(public readonly RenderHook $hook, public readonly string $component) {}

    /** @param string $component The name that the asset module registers it under. */
    public static function make(RenderHook $hook, string $component): self
    {
        return new self($hook, $component);
    }

    /** @param array<string, mixed> $props The same on every page and for every user, guests included where the place shows to them. */
    public function props(array $props): self
    {
        [$this->props, $this->propsUsing] = [$props, null];

        return $this;
    }

    /**
     * Computes the props for the user on the page. Guests never see it. In a place above the page's content (see
     * `RenderHook::isAboveContent()`) they come with the page, which waits for them. In any other, the page asks for them once
     * the component shows.
     *
     *     ->propsUsing(fn (User $user, HookPage $page): array => ['links' => Redirect::to($page->record)->count()])
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser, HookPage): array<string, mixed>  $props
     */
    public function propsUsing(Closure $props): self
    {
        [$this->props, $this->propsUsing] = [[], $props];

        return $this;
    }

    /** @param list<class-string<Resource<*>>> $resources Renders it on their pages alone, and nowhere on a panel that has none of them. */
    public function resources(array $resources): self
    {
        $this->resources = [...$this->resources, ...$resources];

        return $this;
    }

    /** @param list<PageComponent> $pages Renders it on these alone, such as `PageComponent::ResourcesEdit`. */
    public function pages(array $pages): self
    {
        $this->pages = [...$this->pages, ...$pages];

        return $this;
    }
}
