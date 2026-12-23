<?php

declare(strict_types=1);

use Halogen\AssetModule;
use Halogen\Eloquent\Columns;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Table\ColumnGroup;
use Halogen\Table\CustomColumn;
use Halogen\Table\CustomFilter;
use Halogen\Table\Group;
use Halogen\Table\NumberConstraint;
use Halogen\Table\QueryBuilder;
use Halogen\Table\Sum;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Plugins\Recheck;
use Halogen\Tests\Fixtures\Plugins\Redirects;
use Halogen\Tests\Fixtures\Workshop\MechanicResource;
use Halogen\Tests\Fixtures\Workshop\Near;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Fixtures\Workshop\RepairResource;
use Halogen\Tests\WorkshopTestCase;
use Illuminate\Database\Eloquent\Builder;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;

uses(WorkshopTestCase::class);

/** Puts the plugin's column, filter and action in a table that has groups, sums and cells to write. */
function pluggedTable(): void
{
    app()->register(new class(app()) extends PanelProvider
    {
        public function panel(): Panel
        {
            $module = AssetModule::embedded('redirects', dirname(__DIR__).'/Fixtures/Plugins/dist', 'redirects.js')->schema(1)->components(['LinkField']);

            return Panel::make('linked')->renderer(PlainRenderer::class)->accessFor('open-admin')->resources([RepairResource::class, MechanicResource::class])
                ->plugins([new Redirects(also: fn (Panel $panel) => $panel->assetModules([$module]))]);
        }
    });
    repairs(fn (Columns $repair): Table => Table::make([
        TextColumn::make($repair->title)->cardTitle(),
        ColumnGroup::make('Work', [
            TextInputColumn::make($repair->minutes),
            TextColumn::make($repair->position)->summarize(Sum::make()),
            CustomColumn::computed('link', 'LinkField', fn (Repair $repair): string => "/repairs/{$repair->id}")->props(['host' => 'theforge.example']),
        ]),
    ])->filters([
        QueryBuilder::make()->constraints([NumberConstraint::make($repair->minutes)]),
        CustomFilter::make('near', 'LinkField', Near::class)->queryUsing(fn (Builder $query, Near $near) => $query->where('minutes', '<=', (int) $near->km)),
    ])->groups([Group::make($repair->paid)])->defaultGroup($repair->paid)->recordActions([Recheck::class]));
}

it("keeps a plugin's column, filter and action beside a table's groups, sums and cells", function () {
    pluggedTable();
    actingAs(user('editor'));
    $short = repair(['title' => 'Short', 'minutes' => 5, 'position' => 3]);
    repair(['title' => 'Long', 'minutes' => 50, 'position' => 4]);
    $near = 'filter[near][km]=10&filter[near][place][lat]=1&filter[near][place][lng]=1';
    $list = fn (string $query = ''): array => wire(propsOf(get("/linked/repairs?{$query}"), 'ResourcesIndexProps'));

    expect(data_get($list(), 'records.data'))->toHaveCount(2)
        ->and(data_get($list($near), 'records.data.*.title'))->toBe(['Short'])
        ->and(data_get($list($near), 'records.data.0.link'))->toBe("/repairs/{$short->id}")
        ->and(data_get($list($near.'&filter[builder][0][constraint]=minutes&filter[builder][0][operator]=is_min&filter[builder][0][value]=20'), 'records.data'))->toBe([])
        ->and(get("/linked/repairs?{$near}", ['X-Inertia' => 'true', 'X-Inertia-Version' => version('linked'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'allSummaries'])->json('props.allSummaries.position.sum'))->toBe(3);

    patchJson("/linked/repairs/{$short->id}/columns/minutes", ['value' => 8])->assertRedirect();
    post("/linked/repairs/{$short->id}/actions/recheck")->assertRedirect();
    expect($short->refresh()->only(['minutes', 'notes']))->toBe(['minutes' => 8, 'notes' => 'Checked by redirects']);
});
