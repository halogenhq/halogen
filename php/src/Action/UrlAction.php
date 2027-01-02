<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;
use Halogen\Schema\NavigationBadge;
use Halogen\Widgets\ListUrl;
use Illuminate\Database\Eloquent\Model;

/**
 * A link beside the actions, with no endpoint. Its label names it on the wire. A URL that is empty, or whose scheme is
 * none of http, https, mailto and tel, hides it.
 */
final class UrlAction extends Trigger implements Item
{
    public private(set) ?Closure $url = null;

    public private(set) ?Closure $visible = null;

    public private(set) ?Closure $badgeOf = null;

    public private(set) ?string $ability = null;

    /** @var class-string<Model>|null */
    public private(set) ?string $abilityModel = null;

    public private(set) bool $opensInNewTab = false;

    private function __construct(string $label)
    {
        $this->label($label);
        $this->id = $label;
    }

    /** What the wire ID comes from, which a later `label()` doesn't change. */
    public readonly string $id;

    public static function make(string $label): self
    {
        return new self($label);
    }

    public function url(string $url): self
    {
        $this->url = static fn (): string => $url;

        return $this;
    }

    /**
     * The URL of a record. The header of a list or a create page has none to give.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (string|ListUrl<*>|null)  $url
     */
    public function urlUsing(Closure $url): self
    {
        $this->url = $url;

        return $this;
    }

    /**
     * @template TModel of Model
     *
     * @param  Closure(TModel): bool  $visible
     */
    public function visibleUsing(Closure $visible): self
    {
        $this->visible = $visible;

        return $this;
    }

    /** @param class-string<Model>|null $model The model whose policy to ask, where it isn't the resource's. */
    public function visibleFor(string $ability, ?string $model = null): self
    {
        $this->ability = $ability;
        $this->abilityModel = $model;

        return $this;
    }

    /** @param Closure(): (NavigationBadge|null) $badge The badge in a header, read after the page shows. */
    public function countBadgeUsing(Closure $badge): self
    {
        $this->badgeOf = $badge;

        return $this;
    }

    public function openUrlInNewTab(): self
    {
        $this->opensInNewTab = true;

        return $this;
    }
}
