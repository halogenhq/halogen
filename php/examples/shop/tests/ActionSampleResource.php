<?php

declare(strict_types=1);

namespace Tests;

use App\Models\Order;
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
use Halogen\Form\Repeater;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Model;
use ReflectionMethod;
use ReflectionNamedType;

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
    public function __construct(string $model, private readonly Table|Infolist|array $sample, private readonly bool $isOfList = false, private readonly bool $hasItems = false)
    {
        $this->model = $model;
    }

    /**
     * One place for the action, on the model that its `handle()` takes.
     *
     * @param  class-string<HasDefinition<Model, *>>  $action
     */
    public static function of(string $action): self
    {
        /** @var HasDefinition<Model, Input> $handler */
        $handler = app()->make($action);
        $type = ((new ReflectionMethod($action, 'handle'))->getParameters()[0] ?? null)?->getType();
        $given = $type instanceof ReflectionNamedType ? $type->getName() : '';
        $model = is_a($given, Model::class, true) ? $given : Order::class;

        return match (true) {
            $handler instanceof BulkAction, $handler instanceof BulkCollectionAction => new self($model, Table::make([])->toolbarActions([$handler::class])),
            default => new self($model, [$action], $handler instanceof ResourceAction),
        };
    }

    public function form(Columns $record): Form
    {
        return Form::make(! $this->hasItems ? [] : [
            Repeater::hasMany(new Columns(Order::class)->items, fn (Columns $item): array => [TextInput::make($item->quantity)->required()]),
        ]);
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
