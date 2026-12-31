<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Halogen\Tests\WorkshopTestCase;
use Illuminate\Database\Events\TransactionRolledBack;
use Illuminate\Database\QueryException;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Schema;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(WorkshopTestCase::class);

const TAKEN = 'Another record already has these values';

beforeEach(function () {
    actingAs(user('editor'));
    repairs(fn (Columns $repair): Table => Table::make([TextColumn::make($repair->title), TextInputColumn::make($repair->minutes)]));
});

it('says that another record has the values that an index refuses', function () {
    Schema::table('repairs', fn (Blueprint $table) => $table->unique(['minutes']));
    repair(['minutes' => 5]);
    $repair = repair(['title' => 'Radio', 'minutes' => 6]);

    postJson('/workshop/repairs', ['title' => 'Lamp', 'stage' => 'waiting', 'minutes' => 5])->assertConflict()->assertJsonPath('message', TAKEN);
    patchJson("/workshop/repairs/{$repair->id}", ['title' => 'Radio', 'stage' => 'waiting', 'minutes' => 5])->assertConflict()->assertJsonPath('message', TAKEN);
    patchJson("/workshop/repairs/{$repair->id}/columns/minutes", ['value' => 5])->assertConflict()->assertJsonPath('message', TAKEN);

    expect(Repair::query()->pluck('minutes')->all())->toBe([5, 6]);
});

it("names the field of a value that another save took after the form's rules ran", function () {
    Schema::table('repairs', fn (Blueprint $table) => $table->unique(['code']));
    actingAs(user('admin', 'admin@example.com'));
    $takes = fn () => Repair::withoutEvents(fn () => repair(['code' => 'K-1']));
    Repair::creating($takes);
    Event::listen(TransactionRolledBack::class, $takes);

    postJson('/workshop/repairs', ['title' => 'Lamp', 'stage' => 'waiting', 'code' => 'K-1'])->assertUnprocessable()->assertJsonValidationErrorFor('code');
});

function refusal(string $state, int $error): QueryException
{
    $refused = new PDOException('refused');
    $refused->errorInfo = [$state, $error, 'refused'];
    (new ReflectionProperty(Exception::class, 'code'))->setValue($refused, $state);

    return new QueryException('testing', 'insert', [], $refused);
}

it("reads MariaDB's changed record as a taken value only where a rule finds the value", function () {
    actingAs(user('admin', 'admin@example.com'));
    Repair::creating(fn () => throw refusal('HY000', 1020));
    $create = fn () => postJson('/workshop/repairs', ['title' => 'Lamp', 'stage' => 'waiting', 'code' => 'K-1']);

    $create()->assertServerError();
    Event::listen(TransactionRolledBack::class, fn () => Repair::withoutEvents(fn () => repair(['code' => 'K-1'])));
    $create()->assertUnprocessable()->assertJsonValidationErrorFor('code');
});

it('says that a value is past what its column holds', function () {
    Repair::creating(fn () => throw refusal('22001', 0));

    postJson('/workshop/repairs', ['title' => 'Lamp', 'stage' => 'waiting'])->assertConflict()->assertJsonPath('message', 'One of the values is too long or too large to save');
});
