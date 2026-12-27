<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use DateInterval;
use Halogen\Action\Input;
use Halogen\Action\Page;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\Map;
use Halogen\Support\Responsive;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;
use InvalidArgumentException;

/**
 * A widget on a page, as `Widget::make()` starts it. Its data loads after the page unless it says otherwise.
 *
 * @template-contravariant TFilters of Input = Input
 */
final class Placement
{
    /** @internal */
    public const array ALL = [Page::Index, Page::View, Page::Edit];

    /** @internal */
    public private(set) ?string $ability = null;

    /**
     * @internal
     *
     * @var class-string<Model>|null
     */
    public private(set) ?string $abilityModel = null;

    /**
     * @internal
     *
     * @var non-empty-list<Page>
     */
    public private(set) array $pages = self::ALL;

    /** @internal */
    public private(set) bool $isEager = false;

    /** @internal */
    public private(set) ?int $pollingSeconds = null;

    /**
     * @internal
     *
     * @var list<class-string<Model>>
     */
    public private(set) array $models = [];

    /**
     * @internal
     *
     * @var array{int, int}|null
     */
    public private(set) ?array $cache = null;

    /**
     * @internal
     *
     * @var Map<'full'|int>|null
     */
    public private(set) ?Map $columnSpan = null;

    /** @internal */
    public private(set) ?ContainerSize $visibleFrom = null;

    /** @internal */
    public private(set) ?int $placeholderHeight = null;

    /** @internal */
    public private(set) bool $isHiddenByDefault = false;

    /** @param class-string<Widget<TFilters>> $widget */
    public function __construct(
        /** @internal */
        public readonly string $widget,
    ) {}

    /**
     * Who sees it. Without a model, the ability is of the page's record, or of the resource's model on its list.
     *
     * @param  class-string<Model>|null  $model  The model whose policy to ask.
     * @return $this
     */
    public function visibleFor(string $ability, ?string $model = null): self
    {
        [$this->ability, $this->abilityModel] = [$ability, $model];

        return $this;
    }

    /**
     * The pages of the resource that show it, out of its list, its View page and its edit page.
     *
     * @return $this
     */
    public function on(Page $page, Page ...$others): self
    {
        $this->pages = [$page, ...array_values($others)];

        if (in_array(Page::Create, $this->pages, true)) {
            throw new InvalidArgumentException("The page that creates a record shows no widgets, and {$this->widget} is `on()` it.");
        }

        return $this;
    }

    /**
     * Loads the data with the page.
     *
     * @return $this
     */
    public function eager(): self
    {
        $this->isEager = true;

        return $this;
    }

    /**
     * Reads the data again every so many seconds.
     *
     * @return $this
     */
    public function poll(int $seconds): self
    {
        $this->pollingSeconds = $seconds > 0 ? $seconds : throw new InvalidArgumentException("{$this->widget} polls every {$seconds} seconds. Give `poll()` one or more.");

        return $this;
    }

    /**
     * Reads the data again as the panel, or an event that the model's list follows, changes records of the model, on a panel
     * with `broadcasting()`. It then needs no `poll()`, which stays for a panel that no Reverb server reaches.
     *
     * @param  class-string<Model>  $model  Of one of the panel's resources. A table widget follows its own without it.
     * @param  class-string<Model>  ...$others
     * @return $this
     */
    public function live(string $model, string ...$others): self
    {
        $this->models = array_values(array_unique([$model, ...$others]));

        return $this;
    }

    /**
     * Keeps each user's data in the application's cache. Past `$fresh` it still answers, and computes the data again after
     * the response. Past `$stale` it is gone.
     *
     * @param  DateInterval|int  $fresh  In seconds.
     * @param  DateInterval|int  $stale  In seconds.
     * @return $this
     */
    public function cache(DateInterval|int $fresh, DateInterval|int $stale): self
    {
        [$fresh, $stale] = [self::seconds($fresh), self::seconds($stale)];
        $this->cache = $fresh > 0 && $stale >= $fresh
            ? [$fresh, $stale]
            : throw new InvalidArgumentException("{$this->widget} is fresh for {$fresh} seconds and stale after {$stale}. Give `cache()` one or more, and no fewer after them.");

        return $this;
    }

    /**
     * @param  int|array<string, int>  $columns  How many columns, or how many by the container's size, as in `['default' => 1, 'xl' => 2]`.
     * @return $this
     */
    public function columnSpan(int|array $columns): self
    {
        $this->columnSpan = Responsive::counts($columns);

        return $this;
    }

    /** @return $this */
    public function columnSpanFull(): self
    {
        $this->columnSpan = new Map(['default' => 'full']);

        return $this;
    }

    /**
     * Leaves it out of a page narrower than this. A chart there doesn't load its data either.
     *
     * @return $this
     */
    public function visibleFrom(ContainerSize $size): self
    {
        $this->visibleFrom = $size;

        return $this;
    }

    /**
     * The height to keep until the data is there.
     *
     * @return $this
     */
    public function placeholderHeight(int $pixels): self
    {
        $this->placeholderHeight = $pixels > 0 ? $pixels : throw new InvalidArgumentException("{$this->widget} keeps a height of {$pixels} pixels. Give `placeholderHeight()` one or more.");

        return $this;
    }

    /**
     * Leaves it out of a dashboard until the user adds it, on a panel with `dashboardLayouts()`.
     *
     * @return $this
     */
    public function hiddenByDefault(): self
    {
        $this->isHiddenByDefault = true;

        return $this;
    }

    /**
     * @internal
     *
     * @return Widget<TFilters>
     */
    public function widget(): Widget
    {
        /** @var Widget<TFilters> */
        return app($this->widget);
    }

    private static function seconds(DateInterval|int $time): int
    {
        return is_int($time) ? $time : (int) Date::now()->diffInSeconds(Date::now()->add($time));
    }
}
