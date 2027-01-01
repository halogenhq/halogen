<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Support\Name;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * The actions of one place, such as a table's rows or a page's header.
 *
 * @internal
 */
final readonly class BoundActions
{
    /** @param list<BoundAction|BoundGroup> $items */
    private function __construct(public array $items) {}

    public static function none(): self
    {
        return new self([]);
    }

    /**
     * @param  list<Item|class-string<HasDefinition<*, *>>>  $items
     * @param  class-string<Model|Input>  $model  What the place shows: a resource's model, or the data of a page's form.
     */
    public static function of(array $items, string $model, Container $container, bool $isOfRecords = true): self
    {
        return new self(array_map(fn (Item|string $item): BoundAction|BoundGroup => self::bind($item, $model, $container, $isOfRecords), $items));
    }

    /** @return list<BoundAction> */
    public function all(): array
    {
        return self::flatten($this->items);
    }

    public function find(string $name): ?BoundAction
    {
        // A footer's action goes by its parent's name too, as `publish.schedule`.
        [$own, $footer] = [...explode('.', $name, 2), null];
        $found = array_find($this->all(), fn (BoundAction $action): bool => $action->name === $own);

        return $footer === null || $found === null ? $found : $found->footer($footer);
    }

    /**
     * @param  Item|class-string<HasDefinition<*, *>>  $item
     * @param  class-string<Model|Input>  $model
     */
    private static function bind(Item|string $item, string $model, Container $container, bool $isOfRecords): BoundAction|BoundGroup
    {
        return match (true) {
            $item instanceof ActionGroup => new BoundGroup($item, self::of($item->items, $model, $container, $isOfRecords)->items),
            $item instanceof UrlAction => new BoundAction((new Name($item->id))->id(), $isOfRecords ? ActionKind::Url : ActionKind::PageUrl, $item),
            $item instanceof BuiltinAction => new BoundAction($item->builtin(), $item->kind(), $item),
            $item instanceof Configured => self::handler($item->action, $model, $container, $item),
            is_string($item) => self::handler($item, $model, $container),
            default => throw new LogicException($item::class.' is no action of the panel.'),
        };
    }

    /**
     * @param  class-string  $class
     * @param  class-string<Model|Input>  $model
     */
    private static function handler(string $class, string $model, Container $container, ?Configured $configured = null, bool $isFooter = false): BoundAction
    {
        $handler = $container->make($class);
        $handler = $handler instanceof HasDefinition ? $handler->on($model) : $handler;
        $kind = match (true) {
            $handler instanceof Action => ActionKind::Record,
            $handler instanceof BulkAction, $handler instanceof BulkCollectionAction => ActionKind::Bulk,
            $handler instanceof ResourceAction => ActionKind::Resource,
            $handler instanceof FormAction => ActionKind::Form,
            default => throw new LogicException("{$class} is no action. Extend Action, BulkAction, BulkCollectionAction, ResourceAction or FormAction."),
        };
        /** @var Action<Model, Input>|BulkAction<Model, Input>|BulkCollectionAction<Model, Input>|ResourceAction<Model, Input>|FormAction<Model, Input> $handler */
        /** @var Definition<Model, Input> $blank */
        $blank = new Definition;
        /** @var Definition<Model, Input> $definition */
        $definition = $handler->definition($blank);
        if ($configured !== null) {
            /** @var Definition<Model, Input> $definition */
            $definition = ($configured->configure)($definition);
        }

        $footers = array_map(fn (string $footer): BoundAction => self::handler($footer, $model, $container, isFooter: true), $isFooter ? [] : $definition->footerActions);

        return new BoundAction(
            $definition->name ?? (new Name(class_basename($class)))->id(),
            $kind,
            $definition,
            $handler,
            $definition->schema === null || $definition->input === null ? null : Form::make(($definition->schema)(new Columns($definition->input), new Columns($handler->model()))),
            $footers,
        );
    }

    /**
     * @param  list<BoundAction|BoundGroup>  $items
     * @return list<BoundAction>
     */
    private static function flatten(array $items): array
    {
        return array_merge([], ...array_map(fn (BoundAction|BoundGroup $item): array => $item instanceof BoundGroup ? self::flatten($item->items) : [$item], $items));
    }
}
