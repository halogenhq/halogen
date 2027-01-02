<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Item;
use Halogen\Action\PageAction;
use Halogen\Attributes\ClassAttributes;
use Halogen\Attributes\Slug;
use Halogen\I18n\Words;
use Halogen\Navigation\JoinsCluster;
use Halogen\Schema\Width;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/** A page beside the resources. Extend `Page`, `FormPage` or `CustomPage`. */
abstract class PanelPage
{
    use JoinsCluster;

    /** The ability that opens the page, as `Gate::define()` or the policy of `abilityModel()` names it. */
    abstract public function ability(): string;

    /**
     * The model whose policy holds the page's abilities. A gate's own have none.
     *
     * @return class-string<Model>|null
     */
    public function abilityModel(): ?string
    {
        return null;
    }

    /** The page's place in the panel's URLs. A custom page's may hold values after its first segment, as in `providers/{id}`. */
    public function slug(): string
    {
        return ClassAttributes::of($this, Slug::class)->slug ?? $this->name()->id();
    }

    public function title(): string
    {
        return Words::text($this->name()->title());
    }

    public function navigationLabel(): string
    {
        return $this->title();
    }

    /** Whether the panel's activity log keeps the page's saves and the runs of its actions. */
    public function hasActivityLog(): bool
    {
        return true;
    }

    public function maxContentWidth(): ?Width
    {
        return null;
    }

    /** @return list<Item|class-string<PageAction<*>>> */
    public function headerActions(): array
    {
        return [];
    }

    /** Whether a tenant has to pay for the page, in a panel with a billing provider. As the panel says, unless it returns true or false. */
    public function requiresTenantSubscription(): ?bool
    {
        return null;
    }

    /**
     * The page's URL in the panel of the request, under its tenant.
     *
     * @param  array<string, mixed>  $query  With the values that a custom page's slug holds.
     * @param  string|null  $panel  The ID of another panel that has the page.
     */
    final public static function url(array $query = [], ?string $panel = null): string
    {
        $resources = PanelResources::of($panel);

        return $resources->url($resources->get(static::class), 'index', query: $query, isAbsolute: true);
    }

    private function name(): Name
    {
        return new Name(Str::chopEnd(class_basename(static::class), 'Page'));
    }
}
