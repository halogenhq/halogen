<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Events\RecordUpdated;
use Halogen\Panels;
use Halogen\Table\Board;
use Halogen\Table\Calendar;
use Halogen\Table\CheckboxColumn;
use Halogen\Table\SelectColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Table\ToggleColumn;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\Fixtures\Workshop\RepairResource;
use Halogen\Tests\Fixtures\Workshop\Stage;
use Halogen\Tests\WorkshopTestCase;
use Illuminate\Database\Events\QueryExecuted;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Testing\TestResponse;
use PHPUnit\Framework\ExpectationFailedException;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\getJson;
use function Pest\Laravel\json;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(WorkshopTestCase::class);

/** @return TestResponse<Response> */
function writeCell(Repair $repair, string $column, mixed $value, string $version = '*', mixed ...$beside): TestResponse
{
    return patchJson("/workshop/repairs/{$repair->id}/columns/{$column}", ['value' => $value, ...$beside], ['If-Match' => $version]);
}

beforeEach(function () {
    actingAs(user('editor'));
    repairs(fn (Columns $repair): Table => Table::make([
        TextColumn::make($repair->title),
        TextInputColumn::make($repair->minutes)->nullable()->disabledUsing(fn (Repair $repair): bool => $repair->paid),
        SelectColumn::enum($repair->stage)->disabledOptions(Stage::Done),
        SelectColumn::relationship($repair->mechanic->name)->nullable(),
        ToggleColumn::make($repair->paid),
        TextInputColumn::make($repair->code)->visibleFor('seeCode'),
    ]));
});

it("writes a cell through the form's field, its rules and the resource's events", function () {
    Event::fake(RecordUpdated::class);
    $repair = repair(['minutes' => 5]);

    from('/workshop/repairs?sort=title')->patchJson("/workshop/repairs/{$repair->id}/columns/minutes", ['value' => 8])
        ->assertRedirect('/workshop/repairs?sort=title')->assertSessionHas('inertia.flash_data.toasts.0.title', 'Repair saved');
    writeCell($repair, 'minutes', 0)->assertUnprocessable()->assertJsonValidationErrorFor('minutes');
    writeCell($repair, 'paid', 'maybe')->assertUnprocessable();

    expect($repair->refresh()->minutes)->toBe(8);
    Event::assertDispatched(RecordUpdated::class, fn (RecordUpdated $event): bool => $event->changes['minutes'] === 8);
    Event::assertDispatchedTimes(RecordUpdated::class, 1);
});

it('writes no column but those that the user edits in their table', function () {
    $repair = repair(['code' => 'K-9']);

    writeCell($repair, 'title', 'Radio')->assertNotFound();
    writeCell($repair, 'fee', 1)->assertNotFound();
    writeCell($repair, 'code', 'K-1')->assertNotFound();
    patchJson("/workshop/repairs/{$repair->id}/columns/minutes", ['value' => 4, 'title' => 'Radio', 'paid' => true])->assertRedirect();
    expect($repair->refresh()->only(['title', 'paid', 'minutes', 'code']))->toBe(['title' => 'Kettle', 'paid' => false, 'minutes' => 4, 'code' => 'K-9']);

    switchTo(user('admin', 'admin@example.com'));
    writeCell($repair, 'code', 'K-1')->assertRedirect();
    expect($repair->refresh()->code)->toBe('K-1');
});

it("asks the record's policy, the table and the cell on the locked row", function () {
    writeCell(repair(['title' => 'Sealed']), 'minutes', 3)->assertForbidden();
    $paid = repair(['paid' => true, 'minutes' => 5]);
    writeCell($paid, 'minutes', 3)->assertForbidden();
    expect($paid->refresh()->minutes)->toBe(5);
    patchJson('/workshop/repairs/999/columns/minutes', ['value' => 3])->assertNotFound();
    patchJson('/workshop/repairs/x/columns/minutes', ['value' => 3])->assertNotFound();

    // Another request pays for the repair between the read and the lock.
    $repair = repair(['minutes' => 5]);
    $isRead = false;
    Repair::retrieved(function (Repair $one) use ($repair, &$isRead): void {
        if (! $isRead && $one->is($repair)) {
            $isRead = true;
            Repair::query()->whereKey($repair->id)->update(['paid' => true]);
        }
    });
    writeCell($repair, 'minutes', 3)->assertForbidden();
    expect($repair->refresh()->minutes)->toBe(5);
});

it('writes nothing for a user whom the table is read-only for', function () {
    repairs(fn (Columns $repair): Table => Table::make([CheckboxColumn::make($repair->paid)])->readOnlyFor('lookOnly'));
    $repair = repair();
    writeCell($repair, 'paid', true)->assertRedirect();
    switchTo(user('writer', 'writer@example.com'));
    writeCell($repair, 'paid', false)->assertForbidden();
    expect($repair->refresh()->paid)->toBeTrue();

    // A role that holds every check isn't kept from writing.
    switchTo(user('editor', 'editor@example.com'));
    app(Panels::class)->get('workshop')->extensions->authorizers = [fn (): bool => true];
    writeCell($repair, 'paid', false)->assertRedirect();
    expect($repair->refresh()->paid)->toBeFalse();
});

it('refuses a write over a version that another one replaced', function () {
    $repair = repair(['minutes' => 5]);
    $version = data_get(bench(), "recordVersions.{$repair->id}");
    assert(is_string($version));
    writeCell($repair, 'minutes', 6, version: $version)->assertRedirect()->assertSessionHas('inertia.flash_data.toasts.0.status', 'success');
    Session::forget('inertia.flash_data');
    writeCell($repair, 'minutes', 7, version: $version)->assertRedirect()->assertSessionHas('inertia.flash_data.toasts.0.status', 'danger');

    expect($repair->refresh()->minutes)->toBe(6);
});

it('takes the options that a select offers', function () {
    $repair = repair(['stage' => Stage::Waiting]);

    writeCell($repair, 'stage', 'on_bench')->assertRedirect();
    writeCell($repair, 'stage', 'done')->assertUnprocessable()->assertJsonValidationErrorFor('stage');
    writeCell($repair, 'stage', 'lost')->assertUnprocessable();
    writeCell($repair, 'stage', ['waiting'])->assertUnprocessable();
    writeCell($repair, 'stage', null)->assertUnprocessable();
    expect($repair->refresh()->stage)->toBe(Stage::OnBench);

    $done = repair(['stage' => Stage::Done]);
    writeCell($done, 'stage', 'done')->assertRedirect();
    writeCell($done, 'stage', 'lost')->assertUnprocessable();
});

it('chooses a related record that the user lists', function () {
    [$ada, $ghost] = [mechanic('Ada'), mechanic('Ghost')];
    $repair = repair(['mechanic_id' => $ada->id]);
    $haunted = repair(['mechanic_id' => $ghost->id]);

    /** @var array<int, array<string, mixed>> $rows */
    $rows = array_column((array) data_get(bench(), 'records.data'), null, 'id');
    expect(data_get($rows[$repair->id], '$cells.mechanic_id'))->toBe(['label' => 'Ada'])
        ->and($rows[$haunted->id])->not->toHaveKey('$cells');
    getJson('/workshop/repairs/columns/mechanic_id/options?search=ad')->assertOk()->assertJsonPath('data', [['label' => 'Ada', 'value' => (string) $ada->id]]);
    getJson('/workshop/repairs/columns/mechanic_id/options')->assertJsonPath('total', 1);
    getJson('/workshop/repairs/columns/stage/options')->assertNotFound();
    writeCell($repair, 'mechanic_id', $ghost->id)->assertUnprocessable();
    writeCell($repair, 'mechanic_id', null)->assertRedirect();
    expect($repair->refresh()->mechanic_id)->toBeNull();

    switchTo(user('writer', 'writer@example.com'));
    getJson('/workshop/repairs/columns/mechanic_id/options')->assertForbidden();
});

it('disables a cell that the user may not write', function () {
    $repair = repair(['paid' => true]);

    expect(data_get(bench(), 'records.data.0.$cells'))->toBe(['minutes' => ['disabled' => true]]);
});

it('tells the test kit which cells the user edits, and what a select shows', function () {
    /** @var WorkshopTestCase $this */
    $repair = repair(['minutes' => 5, 'mechanic_id' => mechanic('Ada')->id]);
    $paid = repair(['paid' => true]);
    $list = $this->panel('workshop')->resource(RepairResource::class)->index();

    $list->assertCellEnabled('minutes', $repair)->assertCellDisabled('minutes', $paid)->assertCellLabel('mechanic_id', 'Ada', $repair);
    expect(fn () => $list->assertCellEnabled('minutes', $paid))->toThrow(ExpectationFailedException::class, 'should let the user edit the cell [minutes]')
        ->and(fn () => $list->assertCellDisabled('minutes', $repair))->toThrow(ExpectationFailedException::class, 'should disable the cell [minutes]')
        ->and(fn () => $list->assertCellLabel('mechanic_id', 'Ada', $paid))->toThrow(ExpectationFailedException::class, 'should show another label')
        ->and(fn () => $list->assertCellEnabled('fee', $repair))->toThrow(ExpectationFailedException::class, 'should have the column [fee]');
});

it('reads what the list asks for beside its page while a save holds the session, and writes after it', function () {
    repairs(fn (Columns $repair): Table => Table::make([TextInputColumn::make($repair->minutes), SelectColumn::relationship($repair->mechanic->name), TextColumn::computed('reach', fn (Repair $repair): string => 'Far')->lazy()])
        ->defaultSort($repair->position)->withoutPagination()->reorderable($repair->position)->expand(Infolist::make([TextEntry::make($repair->notes)])));
    $repair = repair(['minutes' => 5]);
    holdSession();

    getJson('/workshop/repairs/columns/mechanic_id/options')->assertOk();
    getJson("/workshop/repairs/{$repair->id}/expansion")->assertOk();
    expect(data_get(again('lazy[]='.$repair->id, 'lazyStates'), 'props.lazyStates'))->toHaveCount(1);

    writeCell($repair, 'minutes', 6)->assertStatus(423)->assertHeader('Retry-After');
    postJson('/workshop/repairs/reorderings', ['keys' => [(string) $repair->id]])->assertStatus(423);
    postJson('/workshop/repairs/saved-views', ['name' => 'Mine'])->assertStatus(423);
    expect($repair->refresh()->minutes)->toBe(5);
});

it('writes a cell, a card, a day and an order on rows that another save waits for', function (string $method, string $path, array $sent, int $locked) {
    repairs(fn (Columns $repair): Table => Table::make([TextInputColumn::make($repair->minutes)])->board(Board::enum($repair->stage))->calendar(Calendar::make($repair->due_at))
        ->defaultSort($repair->position)->withoutPagination()->reorderable($repair->position));
    repair(['position' => 1]);
    repair(['position' => 2]);
    $held = [];
    DB::listen(function (QueryExecuted $query) use (&$held): void {
        if (str_ends_with($query->sql, 'for update')) {
            $held[] = $query->bindings;
        }
    });

    json($method, "/workshop/repairs/{$path}", $sent)->assertRedirect();
    expect($held)->toHaveCount(1)->and($held[0] ?? [])->toHaveCount($locked);
})->with([
    'a cell' => ['PATCH', '1/columns/minutes', ['value' => 9], 1],
    'a card' => ['PATCH', '1/columns/stage', ['value' => 'done'], 1],
    'a day' => ['PATCH', '1/columns/due_at', ['value' => '2026-12-24T10:00:00Z'], 1],
    'an order' => ['POST', 'reorderings', ['keys' => ['2', '1']], 2],
])->skip(fn (): bool => DB::getDriverName() === 'sqlite', 'SQLite locks the database, not a row.');
