<?php

declare(strict_types=1);

namespace Halogen\Relations;

use Halogen\Action\Configured;
use Halogen\Action\HasDefinition;
use Halogen\Action\Item;
use Halogen\Action\Page;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Export\Exporter;
use Halogen\Imports\Importer;
use Halogen\RelationGroup;
use Halogen\RelationManager;
use Halogen\Schema\Absent;
use Halogen\Schema\Operation;
use Halogen\Schema\RelationManagerTab;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\Relation;
use ReflectionMethod;

/**
 * A manager where a resource places it: in a tab of its records' pages, or on a page of its own.
 *
 * @internal
 */
final readonly class RegisteredManager
{
    private const string PROP = 'relationManager:';

    /** @var string The method of the owner's model. */
    public string $relation;

    /** @var string As URLs and props have it, such as `reviewed_posts`. */
    public string $name;

    /**
     * @param  RelationManager<Model, Model>  $manager
     * @param  class-string<Model>  $owner
     */
    public function __construct(public RelationManager $manager, public string $owner, public ?RelationGroup $group = null, public bool $isPage = false)
    {
        $this->relation = $manager->resolveRelationship($owner)->name();
        $this->name = str_replace('-', '_', (new Name($this->relation))->id());
    }

    /** The page's place under its record. */
    public function slug(): string
    {
        return (new Name($this->relation))->id();
    }

    public function prop(): string
    {
        return self::PROP.$this->name;
    }

    /** Whether the name is the prop of a manager, which its changes in the activity log go by too. */
    public static function isProp(string $name): bool
    {
        return str_starts_with($name, self::PROP);
    }

    /** Whether it lists a nested resource, whose own form, table and hooks it takes. */
    public function isNested(): bool
    {
        return $this->manager instanceof NestedManager;
    }

    /** @return class-string What the host wrote: the manager, or the nested resource that it lists. */
    public function declaredClass(): string
    {
        return $this->manager instanceof NestedManager ? $this->manager->nested::class : $this->manager::class;
    }

    /** @return Relation<Model, Model, *> */
    public function of(Model $owner): Relation
    {
        if ($this->manager instanceof NestedManager) {
            return $this->manager->of($owner);
        }

        /** @var Relation<Model, Model, *> */
        return $owner->{$this->relation}();
    }

    /** @return class-string<Model> */
    public function related(): string
    {
        return $this->of(new ($this->owner))->getRelated()::class;
    }

    /** Whether the host's class has a method of its own in place of the one that every manager starts with. */
    public function overrides(string $method): bool
    {
        return (new ReflectionMethod($this->manager, $method))->getDeclaringClass()->getName() !== RelationManager::class;
    }

    public function exporter(): ?Exporter
    {
        return $this->manager->export(new Columns($this->related()));
    }

    public function importer(): ?Importer
    {
        return $this->manager->import(new Columns($this->related()));
    }

    /**
     * What stands over the table, the related records' actions and the owner's together.
     *
     * @return list<Item|class-string<HasDefinition<*, *>>>
     */
    public function headerActions(): array
    {
        return $this->manager->resolveHeaderActions($this->owner, $this->related());
    }

    /** @return list<Item|class-string<HasDefinition<*, *>>> */
    public function ownerActions(): array
    {
        return array_values(array_filter($this->headerActions(), self::isOfOwner(...)));
    }

    /** @param Item|class-string<HasDefinition<*, *>> $item */
    public static function isOfOwner(Item|string $item): bool
    {
        return is_string($item) || $item instanceof Configured || $item instanceof UrlAction;
    }

    public function isShownOn(Page $page): bool
    {
        return ! in_array($page === Page::View ? Operation::View : Operation::Edit, $this->manager->hiddenOn(), true);
    }

    public function tab(): RelationManagerTab
    {
        return new RelationManagerTab($this->manager->shownTitle($this->owner), $this->name, icon: $this->manager->icon() ?? Absent::Property);
    }
}
