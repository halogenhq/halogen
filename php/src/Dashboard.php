<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Input;
use Halogen\Attributes\ClassAttributes;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Http\Catalog;
use Halogen\I18n\Words;
use Halogen\Support\Name;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\Placement;
use Halogen\Widgets\Widget;
use Illuminate\Support\Str;

/**
 * A page of widgets, which the panel's `pages()` takes. An empty `slug()` makes it the panel's home.
 *
 * @template TFilters of Input = NoFilters
 */
abstract class Dashboard extends PanelPage
{
    /** @var class-string<TFilters> */
    protected string $filters = NoFilters::class;

    /**
     * In their order. One that has nothing to say of its place goes by its class name.
     *
     * @return list<class-string<Widget<TFilters>>|Placement<TFilters>>
     */
    abstract public function widgets(): array;

    /**
     * The fields over the public properties of `$filters`, which the page's query string fills in and each widget reads
     * from its context.
     *
     * @param  Columns<TFilters>  $filters
     */
    public function filtersForm(Columns $filters): Form
    {
        return Form::make([]);
    }

    /**
     * The columns of the widgets' grid, or how many from each size of the page. Unless set, the widgets of each row fill
     * it: one to a row, two from 42rem and up to three from 64rem.
     *
     * @return int|array<string, int>
     */
    public function columns(): int|array
    {
        return [];
    }

    /** Whether a button opens the filters, rather than the page showing them. */
    public function hasFiltersInModal(): bool
    {
        return false;
    }

    /** Whether the user's browser remembers the filters. */
    public function shouldPersistFilters(): bool
    {
        return false;
    }

    /** Whether each user may arrange its widgets, on a panel with `dashboardLayouts()`. */
    public function hasLayouts(): bool
    {
        return true;
    }

    /** @return list<class-string<Widget<*>>> Those of the panel's `widgets()` that the home leaves out. */
    public function withoutPanelWidgets(): array
    {
        return [];
    }

    public function slug(): string
    {
        return ClassAttributes::of($this, Slug::class)->slug ?? $this->named()->id();
    }

    public function title(): string
    {
        return $this->isHome() ? Catalog::current()->message('pages.dashboard.title') : Words::text($this->named()->title());
    }

    /** The home is the first item of the sidebar already. */
    public function hasNavigation(): bool
    {
        return ! $this->isHome();
    }

    /** @internal */
    final public function isHome(): bool
    {
        return $this->slug() === '';
    }

    /**
     * @internal
     *
     * @return class-string<TFilters>
     */
    final public function filters(): string
    {
        return $this->filters;
    }

    /** @internal */
    final public function resolveFilters(): Form
    {
        return $this->filtersForm(new Columns($this->filters));
    }

    private function named(): Name
    {
        return new Name(Str::chopEnd(class_basename(static::class), 'Dashboard'));
    }
}
