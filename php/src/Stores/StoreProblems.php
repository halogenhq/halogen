<?php

declare(strict_types=1);

namespace Halogen\Stores;

use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Form\RichEditor;
use Halogen\Resource;
use Halogen\Table\Column;
use Halogen\Table\EditableColumn;
use Illuminate\Database\Eloquent\Model;
use ReflectionMethod;

/**
 * What a resource asks of its store that the store doesn't do.
 *
 * @internal
 */
final class StoreProblems
{
    /** What reads or writes a table, by the method that declares it, with what to do instead. */
    private const array OF_TABLES = [
        'query' => 'narrows a query: leave the records out in records() and find()',
        'version' => 'counts the saves in a column: implement VersionsRecords',
        'tenantOwnershipRelationship' => 'narrows a query to the tenant: the store reads the current tenant itself',
        'parentRelationship' => 'nests the records of a table',
        'relationManagers' => 'lists the related records of a table',
        'lenses' => 'narrows a query',
        'globalSearch' => 'searches a table',
        'export' => 'reads a query in chunks',
        'import' => 'writes a table',
    ];

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  RecordStore<Model>  $store
     * @param  list<BoundAction>  $actions
     * @return list<string>
     */
    public static function of(Resource $resource, RecordStore $store, array $actions): array
    {
        if ($store->model() !== $resource->model()) {
            return [$store::class." keeps {$store->model()} records, but the resource's model is {$resource->model()}."];
        }
        $model = new ($resource->model());
        $table = $resource->resolveTable();
        $fields = $resource->resolveForm()->fields;
        $problems = [
            ...array_map(fn (string $problem): string => 'table(): '.$problem, [...$table->sourceProblems(isOfStore: true), ...(new StorePages($store))->problems($table)]),
            ...self::missing($resource, $store, $actions, $table->columns, $table->expansion !== null),
        ];
        foreach (self::OF_TABLES as $method => $why) {
            if ((new ReflectionMethod($resource, $method))->getDeclaringClass()->getName() !== Resource::class) {
                $problems[] = "{$method}() {$why}. Remove it.";
            }
        }
        if ($resource->hasDiscussions()) {
            $problems[] = 'hasDiscussions() keeps comments on the records of a table. Remove it.';
        }
        if ($model->getRouteKeyName() !== $model->getKeyName()) {
            $problems[] = "{$model->getRouteKeyName()} is the route key, and a store finds a record by its key [{$model->getKeyName()}] alone.";
        }
        if ($fields === [] && ($resource->hasCreatePage() || $resource->hasEditPage())) {
            $problems[] = 'form() has no field for its Create and edit pages. Add one, or return false from hasCreatePage() and hasEditPage().';
        }
        foreach ($fields as $field) {
            $problems = [...$problems, ...array_map(fn (string $problem): string => "form(): [{$field->name()}] {$problem}", self::ofField($field))];
        }
        foreach ($resource->resolveInfolist()->entries ?? [] as $entry) {
            if ($entry->column instanceof RelatedColumn || $entry->column instanceof Aggregate) {
                $problems[] = "infolist(): [{$entry->name()}] reads a relation, which a record of a store has none of. Put the value on the record.";
            }
        }
        foreach ($actions as $action) {
            if ($action->own()->isAtomic ?? false) {
                $problems[] = "[{$action->name}] is atomic(), and a store has no transaction that takes its writes back.";
            }
        }

        return $problems;
    }

    /**
     * The interfaces that the resource's parts need, and the store lacks.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  RecordStore<Model>  $store
     * @param  list<BoundAction>  $actions
     * @param  list<Column>  $columns
     * @return list<string>
     */
    private static function missing(Resource $resource, RecordStore $store, array $actions, array $columns, bool $expands): array
    {
        $needs = [
            ['Its Create page', $resource->hasCreatePage(), [CreatesRecords::class], 'return false from hasCreatePage()'],
            ['Its edit page', $resource->hasEditPage(), [FindsRecords::class, UpdatesRecords::class], 'return false from hasEditPage()'],
            ['Its View page', $resource->hasViewPage(), [FindsRecords::class], 'return false from hasViewPage()'],
            ['expand()', $expands, [FindsRecords::class], 'remove it'],
        ];
        foreach ($columns as $column) {
            $needs[] = ["The column [{$column->name()}], which writes its cells,", $column instanceof EditableColumn, [FindsRecords::class, UpdatesRecords::class], 'show it in a TextColumn'];
        }
        foreach ($actions as $action) {
            $isOnRecords = $action->isOnRecords() || $action->kind === ActionKind::Bulk;
            $needs[] = ["The action [{$action->name}]", $isOnRecords, [FindsRecords::class, ...match (true) {
                $action->definition instanceof DeleteAction, $action->definition instanceof DeleteBulkAction => [DeletesRecords::class],
                $action->definition instanceof ReplicateAction => [CreatesRecords::class],
                $action->own()->isUndoable ?? false => [UpdatesRecords::class],
                default => [],
            }], 'remove it'];
        }
        $problems = [];
        foreach ($needs as [$what, $isDeclared, $interfaces, $instead]) {
            $lacks = $isDeclared ? array_filter($interfaces, fn (string $interface): bool => ! $store instanceof $interface) : [];
            if ($lacks !== []) {
                $problems[] = "{$what} needs ".$store::class.' to implement '.implode(' and ', array_map(class_basename(...), $lacks)).", or {$instead}.";
            }
        }

        return $problems;
    }

    /** @return list<string> */
    private static function ofField(Field $field): array
    {
        return array_keys(array_filter([
            'reads or writes a relation, which a record of a store has none of. Keep the value on the record.' => $field->column instanceof RelatedColumn || $field instanceof RelatedRecord
                || $field instanceof ListField && ! $field->isJson() || $field instanceof ChoosesRecords && ($field->relatedRecords() !== null || $field->link() !== null),
            'is unique(), which reads the table of the records. Refuse the value in the store, with a ValidationException.' => isset($field->lookups['unique']),
            'is collaborative(), which shares the records of a table.' => $field instanceof RichEditor && $field->isShared(),
        ]));
    }
}
