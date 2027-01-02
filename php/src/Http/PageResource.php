<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Dashboard;
use Halogen\Eloquent\Columns;
use Halogen\Events\PageActionRan;
use Halogen\Events\ResourceActionRan;
use Halogen\Form\Form;
use Halogen\FormPage;
use Halogen\Http\Pages\OfRecord;
use Halogen\Page;
use Halogen\PanelPage;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TableSource;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\Placement;
use Halogen\Widgets\Widget;
use Halogen\Widgets\WidgetProps;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/**
 * A page as what runs a form and its actions takes a resource: one that has no records, and that the page's own abilities
 * open.
 *
 * @internal
 *
 * @extends \Halogen\Resource<Model>
 */
final class PageResource extends Resource
{
    protected string $model = NoRecord::class;

    /** @var list<Placement<NoFilters>> */
    public readonly array $added;

    /** @param list<class-string<Widget<NoFilters>>|Placement<NoFilters>> $added The panel's own widgets, on its home. */
    public function __construct(public private(set) PanelPage $page, array $added = [])
    {
        $this->added = WidgetProps::placed($added);
    }

    /**
     * The page's name among the panel's, which more than one resource may have.
     *
     * @param  class-string  $holder  The class of the record's resource.
     * @param  class-string  $page
     */
    public static function nameOf(string $holder, string $page): string
    {
        return "{$page}@{$holder}";
    }

    /** @return class-string What the host wrote. */
    public function declaredClass(): string
    {
        return $this->page instanceof OfRecord ? $this->page->declared()::class : $this->page::class;
    }

    protected function bound(Model $parent): void
    {
        if ($this->page instanceof OfRecord) {
            $this->page = $this->page->withRecord($parent);
            $holder = $this->parentResource()?->around($parent);
            if ($holder !== null) {
                $this->nestIn($holder);
            }
        }
    }

    /** @return list<Placement<NoFilters>> Those of the panel that the page neither has nor leaves out. */
    public function panelWidgets(): array
    {
        if (! $this->page instanceof Dashboard) {
            return [];
        }
        $own = array_map(fn (Placement $placed): string => $placed->widget()->name(), WidgetProps::placed($this->page->widgets()));
        $without = $this->page->withoutPanelWidgets();

        return array_values(array_filter($this->added, fn (Placement $placed): bool => ! in_array($placed->widget, $without, true) && ! in_array($placed->widget()->name(), $own, true)));
    }

    /** @return list<Placement<*>> All that a dashboard shows or offers, whoever may see it. */
    public function widgets(): array
    {
        return $this->page instanceof Dashboard ? [...WidgetProps::placed($this->page->widgets()), ...$this->panelWidgets()] : [];
    }

    /**
     * What the host declared: the resource, or the page that this stands for.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return \Halogen\Resource<Model>|PanelPage
     */
    public static function declared(Resource $resource): Resource|PanelPage
    {
        return $resource instanceof self ? $resource->page : $resource;
    }

    /** Whether it holds actions of the panel's own, such as the user menu's, and is no page. */
    public function isPanelsOwn(): bool
    {
        return $this->page instanceof PanelActionsPage;
    }

    public function slug(): string
    {
        return $this->page->slug();
    }

    public function cluster(): ?string
    {
        return $this->page->cluster();
    }

    public function requiresTenantSubscription(): ?bool
    {
        return $this->page->requiresTenantSubscription();
    }

    public function hasDiscussions(): bool
    {
        return $this->page instanceof Page && $this->page->hasDiscussions();
    }

    public function isSimple(): bool
    {
        return true;
    }

    public function form(Columns $columns): Form
    {
        return match (true) {
            $this->page instanceof Page => $this->page->resolveForm(),
            $this->page instanceof Dashboard => $this->page->resolveFilters(),
            default => Form::make([]),
        };
    }

    public function table(Columns $columns): Table
    {
        return Table::make([]);
    }

    public function source(): ?SourceResource
    {
        $class = $this->page instanceof Page ? $this->page->table() : null;
        if ($class === null) {
            return null;
        }
        /** @var TableSource<Model> $source */
        $source = app($class);

        return new SourceResource($this, $source);
    }

    public function indexHeaderActions(): array
    {
        return $this->page->headerActions();
    }

    /** What the page's form does with its fields: a page that mounts nothing starts from their defaults. */
    public function operation(): Operation
    {
        return $this->page instanceof OfRecord || $this->page instanceof Page && $this->page->mount() !== null ? Operation::Edit : Operation::Create;
    }

    /**
     * The event of an action that ran on no record.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public static function ran(string $panel, Resource $resource, string $action): ResourceActionRan|PageActionRan
    {
        return $resource instanceof self
            ? new PageActionRan($panel, $resource->isPanelsOwn() ? null : $resource->page::class, $action, Auth::id())
            : new ResourceActionRan($panel, ManagedResource::classOf($resource), $action, Auth::id());
    }

    /** What the gate is asked for one of a resource's abilities. */
    public function abilityFor(string $ability): string
    {
        $submit = $this->page instanceof FormPage ? $this->page->submitAbility() : null;

        return match ($ability) {
            'viewAny', 'view' => $this->page->ability(),
            'create', 'update' => $submit ?? $this->page->ability(),
            default => $ability,
        };
    }

    /** @return class-string<Model>|null */
    public function abilityModel(): ?string
    {
        return $this->parentResource()?->model() ?? $this->page->abilityModel();
    }
}
