<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Accounts\AccountResource;
use Halogen\Action\ActionProblems;
use Halogen\Appearance\CustomColors;
use Halogen\Authorization\AbilityProblems;
use Halogen\Console\MissingResource;
use Halogen\Eloquent\ColumnProblems;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Entries\EntryProblems;
use Halogen\Export\ExporterProblems;
use Halogen\Form\Field;
use Halogen\Form\FieldProblems;
use Halogen\Form\FormProblems;
use Halogen\Form\ItemProblems;
use Halogen\Form\MorphKey;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceActions;
use Halogen\Http\SourceResource;
use Halogen\Imports\ImporterProblems;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\ManagerProblems;
use Halogen\Relations\RelationManagers;
use Halogen\Support\DrawnByHost;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\TableProblems;
use Halogen\Tenancy\Tenant;
use Halogen\Transfers\TransferProblems;
use Halogen\Widgets\WidgetProblems;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * One check of what a panel declares: what it found so far, and the areas that it goes through, which call one another.
 *
 * @internal
 */
final class DeclarationCheck
{
    /** @var array<\Halogen\Resource<Model>> Those of the models and the stores. */
    public readonly array $declared;

    /** @var array<\Halogen\Resource<Model>> */
    public readonly array $lenses;

    /** @var array<PageResource> */
    public readonly array $declaredPages;

    /** @var array<AccountResource> */
    public readonly array $accounts;

    /** @var class-string<Model&Tenant>|null */
    public readonly ?string $tenants;

    /** @var list<string>|null The names of the colors that the panel registers. */
    public readonly ?array $registered;

    /** The model of the users whom an ImpersonateAction may act as. */
    public readonly ?string $impersonated;

    /** @var list<string> */
    public array $missing = [];

    /** @var array<string, array<string, array{type_name: string, type: string, nullable: bool}>> The columns of each table that the check read. */
    public array $readTables = [];

    /** @var list<array{string, string, bool, array<string, mixed>}> Where each component of the host's shows, its name, whether it's a page, and the props that it always gets. */
    public array $components = [];

    public bool $hasUploads = false;

    public bool $keepsActionFiles = false;

    /** Whether the fields that the check reads are those of an action's modal, whose run takes their files. */
    public bool $isOfAction = false;

    /** @var \Halogen\Resource<Model>|null What the request serves, while it is checked. */
    public ?Resource $served = null;

    /** @var array<string, int> Where each queued action is, with the seconds that a job of it takes at most. */
    public array $queued = [];

    /** @var array<string, int> Where each export with a timeout() of its own is, with its seconds. */
    public array $exportTimeouts = [];

    // Each area holds the check, which makes one as it is asked and holds none.
    public AbilityProblems $abilities {
        get => new AbilityProblems($this);
    }

    public ActionProblems $actions {
        get => new ActionProblems($this);
    }

    public ColumnProblems $columns {
        get => new ColumnProblems($this);
    }

    public EntryProblems $entries {
        get => new EntryProblems($this);
    }

    public ExporterProblems $exports {
        get => new ExporterProblems($this);
    }

    public FieldProblems $fields {
        get => new FieldProblems($this);
    }

    public FormProblems $forms {
        get => new FormProblems($this);
    }

    public ImporterProblems $imports {
        get => new ImporterProblems($this);
    }

    public ItemProblems $items {
        get => new ItemProblems($this);
    }

    public ManagerProblems $managers {
        get => new ManagerProblems($this);
    }

    public PageProblems $pages {
        get => new PageProblems($this);
    }

    public ResourceProblems $resources {
        get => new ResourceProblems($this);
    }

    public TableProblems $tables {
        get => new TableProblems($this);
    }

    public WidgetProblems $widgets {
        get => new WidgetProblems($this);
    }

    /**
     * @param  array<\Halogen\Resource<Model>>  $resources
     * @param  list<string>  $problems  Those of the panel's own settings.
     */
    public function __construct(
        public readonly Gate $gate,
        public readonly ResourceActions $boundActions,
        public readonly RelationManagers $relationManagers,
        public readonly TransferProblems $transferProblems,
        array $resources,
        public readonly ?PanelDefinition $panel,
        public array $problems,
        public bool $readsTables,
    ) {
        $this->declaredPages = array_filter($resources, fn (Resource $resource): bool => $resource instanceof PageResource);
        $this->lenses = array_filter($resources, fn (Resource $resource): bool => $resource->lens() !== null);
        $this->accounts = array_filter($resources, fn (Resource $resource): bool => $resource instanceof AccountResource);
        $this->declared = array_diff_key($resources, $this->declaredPages, $this->lenses, $this->accounts);
        $this->tenants = $panel?->tenant;
        $this->registered = $panel?->look->colors()->registered();
        $this->impersonated = $panel?->accounts->impersonates ? $panel->userModel() : null;
    }

    public function colors(string $at, object $declared): void
    {
        foreach ($this->registered === null ? [] : array_diff(CustomColors::in($declared), $this->registered) as $name) {
            $this->problems[] = "{$at} names the color [{$name}], which the panel doesn't have. Add it to its colors() with `register('{$name}', '#0d9488')`.";
        }
    }

    /** @param list<object> $parts */
    public function drawn(string $at, array $parts): void
    {
        foreach ($parts as $part) {
            if ($part instanceof DrawnByHost) {
                $this->components[] = [$at, $part->component, false, $part->props];
            }
        }
    }

    /**
     * @param  class-string<Model>  $model
     * @return \Halogen\Resource<Model>|null
     */
    public function resourceOf(string $model): ?Resource
    {
        return array_find($this->declared, fn (Resource $resource): bool => $resource->model() === $model);
    }

    /** @param class-string<Model> $model */
    public function unlisted(string $at, string $model): string
    {
        return "{$at}: the panel has no resource of {$model}, whose query and policy say which records it offers. Create one with `".MissingResource::command($model, $this->panel->id ?? 'admin').'`.';
    }

    // A field of a relation that the model lacks, or of another kind, can't tell its name.
    public static function kindOf(Field|Column|Filter $item): string
    {
        return match (true) {
            $item instanceof MorphKey => 'MorphToSelect',
            $item instanceof RelatedRecord => 'Related record',
            default => class_basename($item),
        };
    }

    public static function isNamed(Field $field): bool
    {
        return ! $field->column instanceof RelatedColumn || $field instanceof Repeater || $field instanceof RelatedRecord || is_a($field->column->relationType() ?? '', BelongsTo::class, true);
    }

    /**
     * @param  array<string>  $names
     * @return list<string>
     */
    public static function twice(array $names): array
    {
        return array_values(array_unique(array_diff_key($names, array_unique($names))));
    }

    /** @param \Halogen\Resource<Model> $resource */
    public static function at(Resource $resource): string
    {
        return match (true) {
            $resource instanceof ManagedResource => $resource->registered->declaredClass(),
            $resource instanceof SourceResource => $resource->source::class,
            $resource->lens() !== null => $resource::class."'s {$resource->lens()->name} lens",
            default => $resource::class,
        };
    }
}
