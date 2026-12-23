<?php

declare(strict_types=1);

namespace Tests;

use Halogen\Action\Action;
use Halogen\Action\BulkAction;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\Input;
use Halogen\Action\Item;
use Halogen\Action\ResourceAction;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Model;

/**
 * A resource that shows a sample's actions.
 *
 * @extends \Halogen\Resource<Model>
 */
final class ActionSampleResource extends Resource
{
    /**
     * @param  class-string<Model>  $model
     * @param  Table|Infolist|list<Item|class-string<HasDefinition<*, *>>>  $sample  The rows', or a header's.
     */
    public function __construct(string $model, private readonly Table|Infolist|array $sample, private readonly bool $isOfList = false)
    {
        $this->model = $model;
    }

    /**
     * One place for the action, by what it runs on.
     *
     * @param  class-string<HasDefinition<Model, *>>  $action
     */
    public static function of(string $action): self
    {
        /** @var HasDefinition<Model, Input> $handler */
        $handler = app()->make($action);

        return match (true) {
            $handler instanceof BulkAction, $handler instanceof BulkCollectionAction => new self($handler->model(), Table::make([])->toolbarActions([$handler::class])),
            default => new self($handler->model(), [$action], $handler instanceof ResourceAction),
        };
    }

    public function form(Columns $record): Form
    {
        return Form::make([]);
    }

    public function table(Columns $record): Table
    {
        return $this->sample instanceof Table ? $this->sample : Table::make([])->recordActions([]);
    }

    public function infolist(Columns $record): ?Infolist
    {
        return $this->sample instanceof Infolist ? $this->sample : null;
    }

    public function indexHeaderActions(): array
    {
        /** @var list<Item|class-string<ResourceAction<*, *>>> */
        return is_array($this->sample) && $this->isOfList ? $this->sample : [];
    }

    public function viewHeaderActions(Columns $record): array
    {
        /** @var list<Item|class-string<Action<*, *>|ResourceAction<*, *>>> */
        return is_array($this->sample) && ! $this->isOfList ? $this->sample : [];
    }
}
