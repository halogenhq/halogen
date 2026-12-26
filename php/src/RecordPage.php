<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Input;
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
 * @template TModel of Model
 * @template TData of Input
 */
abstract class RecordPage
{
    /** @var class-string<TData> */
    protected string $data;

    /** @param Columns<TData> $columns */
    abstract public function form(Columns $columns): Form;

    /**
     * What the page shows of the record.
     *
     * @param  TModel  $record
     * @return TData
     */
    abstract public function mount(Model $record): Input;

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

    /**
     * What the page has over its content, such as the record's name, in place of its title.
     *
     * @param  TModel  $record
     * @param  TData  $data  What `mount()` gave.
     */
    public function heading(Model $record, Input $data): ?string
    {
        return null;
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
