<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
use Halogen\Table\Group;
use Halogen\Table\QueryBuilder;
use Halogen\Table\RelationshipConstraint;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Dispatch> */
final class DispatchResource extends Resource
{
    protected string $model = Dispatch::class;

    public static bool $asksEnvoys = true;

    public function form(Columns $dispatch): Form
    {
        return Form::make([]);
    }

    public function globalSearch(Columns $dispatch): GlobalSearch
    {
        return GlobalSearch::make(self::$asksEnvoys ? [$dispatch->title, $dispatch->envoy->name] : [$dispatch->title]);
    }

    public function table(Columns $dispatch): Table
    {
        $name = $dispatch->envoy->name;
        $table = Table::make([
            TextColumn::make($dispatch->title)->sortable()->searchable(),
            self::$asksEnvoys ? TextColumn::relationship($name)->sortable()->searchable() : TextColumn::relationship($name),
            TextColumn::computed('byline', fn (Dispatch $dispatch): string => $dispatch->envoy->name ?? '')->sortableBy(self::$asksEnvoys ? $name : $dispatch->title),
        ]);

        return ! self::$asksEnvoys ? $table : $table->searchable([$name])
            ->groups([Group::relationship($name)])
            ->filters([QueryBuilder::make()->constraints([RelationshipConstraint::make($dispatch->envoy)])]);
    }
}
