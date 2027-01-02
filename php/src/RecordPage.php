<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Action;
use Halogen\Action\Input;
use Halogen\Action\Item;
use Halogen\Action\ResourceAction;
use Halogen\Attributes\ClassAttributes;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\I18n\Words;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;
use Halogen\Support\Name;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\Placement;
use Halogen\Widgets\Widget;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * A page of one record beside its View and edit pages, read-only, over the public properties of a class of the host's.
 * `SubNavigationPage::page()` gives it to a resource. Extend `RecordFormPage` for one that the user saves.
 *
 * `mount()` gives what the page shows of the record. A page may add `heading(TModel $record, TData $data): ?string`, which it
 * has over its content in place of its title. Both name the page's own model and data class.
 *
 * @template TModel of Model
 * @template TData of Input
 *
 * @method TData mount(TModel $record)
 */
abstract class RecordPage
{
    /** @var class-string<TData> */
    protected string $data;

    /** @param Columns<TData> $columns */
    abstract public function form(Columns $columns): Form;

    /** The ability that opens the page, asked of the record's policy beside `view`. */
    public function ability(): ?string
    {
        return null;
    }

    /** The page's place under the record's. */
    public function slug(): string
    {
        return ClassAttributes::of($this, Slug::class)->slug ?? $this->name()->id();
    }

    public function title(): string
    {
        return Words::text($this->name()->title());
    }

    public function navigationIcon(): Icon|CustomIcon|null
    {
        return ClassAttributes::of($this, Navigation::class)?->icon;
    }

    public function subheading(): ?string
    {
        return null;
    }

    public function maxContentWidth(): ?Width
    {
        return null;
    }

    /**
     * The actions over the page, which run on the record as those of its View page do. Each asks its own policy, whatever
     * `ability()` asks.
     *
     * @return list<Item|class-string<Action<*, *>|ResourceAction<*, *>>>
     */
    public function headerActions(): array
    {
        return [];
    }

    /**
     * The widgets over the form, which read the record with `$context->record()`.
     *
     * @return list<class-string<Widget<NoFilters>>|Placement<NoFilters>>
     */
    public function headerWidgets(): array
    {
        return [];
    }

    /** @return list<class-string<Widget<NoFilters>>|Placement<NoFilters>> */
    public function footerWidgets(): array
    {
        return [];
    }

    /** @return class-string<TData> */
    final public function data(): string
    {
        return $this->data;
    }

    /**
     * The page's URL in the panel of the request, under its tenant.
     *
     * @param  TModel  $record
     * @param  class-string<\Halogen\Resource<*>>|null  $resource  The one whose page it is, where several list it.
     */
    final public static function url(Model $record, ?string $resource = null): string
    {
        return app(PanelResources::class)->recordPageUrl(static::class, $record, $resource);
    }

    private function name(): Name
    {
        return new Name(Str::chopEnd(class_basename(static::class), 'Page'));
    }
}
