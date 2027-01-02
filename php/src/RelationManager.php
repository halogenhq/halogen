<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Action\Action;
use Halogen\Action\AssociateAction;
use Halogen\Action\AttachAction;
use Halogen\Action\Configured;
use Halogen\Action\CreateAction;
use Halogen\Action\ExportAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\ImportAction;
use Halogen\Action\Item;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\Imports\Importer;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\Operation;
use Halogen\Support\Name;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasManyThrough;

/**
 * The records that one relation relates to a record, on its View and edit pages or on a page of their own. The related
 * model's own resource says which of them the user reaches, and its policy what they may do with each.
 *
 * @template TOwner of Model
 * @template TRelated of Model
 */
abstract class RelationManager
{
    /** @use HasWriteHooks<TRelated> */
    use HasWriteHooks;

    /**
     * A HasMany, MorphMany, BelongsToMany, MorphToMany or HasManyThrough of the owner's model.
     *
     * @param  Columns<TOwner>  $owner
     * @return Relation<*>
     */
    abstract public function relationship(Columns $owner): Relation;

    /** @param Columns<TRelated> $columns */
    abstract public function form(Columns $columns): Form;

    /** @param Columns<TRelated> $columns */
    abstract public function table(Columns $columns): Table;

    /**
     * What the user downloads of the list. `Exporter::make()` holds the list's own columns.
     *
     * @param  Columns<TRelated>  $columns
     */
    public function export(Columns $columns): ?Exporter
    {
        return null;
    }

    /**
     * What a file of the user's writes.
     *
     * @param  Columns<TRelated>  $columns
     */
    public function import(Columns $columns): ?Importer
    {
        return null;
    }

    /** The label of the tab, or the title of the page. */
    public function title(): ?string
    {
        return null;
    }

    public function icon(): Icon|CustomIcon|null
    {
        return null;
    }

    /** Whether the table loads with the page, rather than once its tab opens. */
    public function isEager(): bool
    {
        return false;
    }

    /** @param TOwner $owner */
    public function badge(Model $owner): ?NavigationBadge
    {
        return null;
    }

    /**
     * Where false, the owner's pages leave the manager out and its URLs are a 404.
     *
     * @param  TOwner  $owner
     */
    public function isVisible(Model $owner): bool
    {
        return true;
    }

    /**
     * Whether the owner's View page leaves out the built-in actions that write, such as Create, Edit, Delete and Attach,
     * and Import. The application's own actions, View and Export show there either way, under their own abilities.
     */
    public function isReadOnly(): bool
    {
        return true;
    }

    /** @return list<Operation> The pages of the owner that leave the manager out, View or Edit. */
    public function hiddenOn(): array
    {
        return [];
    }

    /**
     * The column that a related record goes by, in place of its resource's.
     *
     * @param  Columns<TRelated>  $columns
     * @return Column<TRelated, mixed>|null
     */
    public function recordTitle(Columns $columns): ?Column
    {
        return null;
    }

    /**
     * What stands over the table, in place of Create: the actions of the related records, and an `Action` or a `UrlAction` of
     * the owner, which its own policy decides on and a read-only manager shows too.
     *
     * @param  Columns<TRelated>  $columns
     * @return list<CreateAction|AttachAction|AssociateAction|ExportAction|ImportAction|UrlAction|Configured|class-string<Action<*, *>>>|null
     */
    public function headerActions(Columns $columns): ?array
    {
        return null;
    }

    /**
     * What an attach writes on the row of the join table, whose fields bind to the model that the relation is `using()`:
     * `new Columns(Beat::class)`.
     */
    public function joinRowForm(): ?Form
    {
        return null;
    }

    /**
     * @internal
     *
     * @param  class-string<Model>  $owner
     * @return Relation<*>
     */
    final public function resolveRelationship(string $owner): Relation
    {
        /** @var Columns<TOwner> $columns */
        $columns = new Columns($owner);

        return $this->relationship($columns);
    }

    /**
     * @internal
     *
     * @param  class-string<Model>  $owner
     */
    final public function shownTitle(string $owner): string
    {
        return $this->title() ?? (new Name($this->resolveRelationship($owner)->name()))->title();
    }

    /**
     * @internal
     *
     * @param  class-string<TRelated>  $related
     * @return Column<TRelated, mixed>|null
     */
    final public function resolveRecordTitle(string $related): ?Column
    {
        return $this->recordTitle(new Columns($related));
    }

    /**
     * @internal
     *
     * @param  class-string<TRelated>  $related
     * @return list<Item|class-string<HasDefinition<*, *>>>
     */
    final public function resolveHeaderActions(string $owner, string $related): array
    {
        /** @var class-string<Model> $owner */
        $isThrough = is_a($this->resolveRelationship($owner)->relationType(), HasManyThrough::class, true);

        // Nothing says which of the records between them a new one joins.
        return $this->headerActions(new Columns($related)) ?? ($isThrough ? [] : [CreateAction::make()]);
    }
}
