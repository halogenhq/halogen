<?php

declare(strict_types=1);

namespace Halogen\Relations;

use Halogen\Action\CreateAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Export\Exporter;
use Halogen\Form\Form;
use Halogen\Imports\Importer;
use Halogen\RelationManager;
use Halogen\Resource;
use Halogen\ResourceRelationManager;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;
use LogicException;

/**
 * The manager that lists a nested resource's records on the pages of their parent.
 *
 * @internal
 *
 * @extends RelationManager<Model, Model>
 */
final class NestedManager extends RelationManager
{
    /** @param \Halogen\Resource<Model> $nested */
    public function __construct(public readonly Resource $nested, private readonly ResourceRelationManager $placed) {}

    /** Named for the nested resource, whose owner's model needs no relation to it. */
    public function relationship(Columns $owner): Relation
    {
        return new Relation($this->nested->parentLink()?->getRelated()::class ?? throw new LogicException($this->nested::class.' is nested under no resource. Name its parentRelationship().'), $this->nested->slug(), HasMany::class);
    }

    /** @return HasMany<Model, Model> */
    public function of(Model $owner): HasMany
    {
        $link = $this->nested->parentLink();

        return $owner->hasMany($this->nested->model(), $link?->getForeignKeyName(), $link?->getOwnerKeyName());
    }

    public function form(Columns $columns): Form
    {
        return $this->nested->form($columns);
    }

    public function table(Columns $columns): Table
    {
        return $this->nested->table($columns);
    }

    public function export(Columns $columns): ?Exporter
    {
        return $this->nested->export($columns);
    }

    public function import(Columns $columns): ?Importer
    {
        return $this->nested->import($columns);
    }

    public function title(): string
    {
        return $this->nested->navigationLabel();
    }

    public function icon(): Icon|CustomIcon|null
    {
        return $this->nested->navigationIcon();
    }

    public function isEager(): bool
    {
        return $this->placed->isEager;
    }

    public function isReadOnly(): bool
    {
        return $this->placed->isReadOnly;
    }

    public function hiddenOn(): array
    {
        return $this->placed->hiddenOn;
    }

    public function headerActions(Columns $columns): array
    {
        return [CreateAction::make()];
    }
}
